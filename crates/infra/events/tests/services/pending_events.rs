/*
 * Copyright (C) 2026 - Universidad Politécnica de Madrid - UPM
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

//! `TransactionalEventSink` and `PendingEventsWorker` with mocked repositories (`sea-orm`).

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Notify, broadcast};
use ymir_core::errors::Errors;
use ymir_data::repo::sea_orm::{
    AutocommitUnitOfWorkFactory, Executor, UnitOfWork, UnitOfWorkFactoryTrait,
};
use ymir_events::data::DataFactoryTrait;
use ymir_events::data::repo::traits::{
    EventDeadLetterRepoTrait, EventDeliveryRepoTrait, EventOutboxRepoTrait, EventStoreRepoTrait,
    EventSubscriptionRepoTrait, MockEventOutboxRepoTrait, MockEventStoreRepoTrait,
};
use ymir_events::entities::DeliveryStatus;
use ymir_events::{EventEnvelope, EventSinkTrait, PendingEventsWorker, TransactionalEventSink};

use crate::support::fixtures::{Repos, envelope, subscription};

/// The same mocked repositories for the pool and for any transaction.
#[derive(Clone)]
struct MockFactory {
    events: Arc<dyn EventStoreRepoTrait>,
    subscriptions: Arc<dyn EventSubscriptionRepoTrait>,
    deliveries: Arc<dyn EventDeliveryRepoTrait>,
    dead_letters: Arc<dyn EventDeadLetterRepoTrait>,
    outbox: Arc<dyn EventOutboxRepoTrait>,
}

impl MockFactory {
    fn over(repos: Repos) -> Arc<dyn DataFactoryTrait> {
        Arc::new(Self {
            events: Arc::new(repos.events),
            subscriptions: Arc::new(repos.subscriptions),
            deliveries: Arc::new(repos.deliveries),
            dead_letters: Arc::new(repos.dead_letters),
            outbox: Arc::new(MockEventOutboxRepoTrait::new()),
        })
    }
}

impl DataFactoryTrait for MockFactory {
    fn event_repository(&self) -> Arc<dyn EventStoreRepoTrait> {
        self.events.clone()
    }

    fn subscription_repository(&self) -> Arc<dyn EventSubscriptionRepoTrait> {
        self.subscriptions.clone()
    }

    fn delivery_repository(&self) -> Arc<dyn EventDeliveryRepoTrait> {
        self.deliveries.clone()
    }

    fn dlq_repository(&self) -> Arc<dyn EventDeadLetterRepoTrait> {
        self.dead_letters.clone()
    }

    fn outbox_repository(&self) -> Arc<dyn EventOutboxRepoTrait> {
        self.outbox.clone()
    }

    fn scoped(&self, _exec: &Executor) -> Arc<dyn DataFactoryTrait> {
        Arc::new(self.clone())
    }
}

/// The pending-events worker over `repos`, in autocommit, sending to `tx` and waking `retry`.
fn worker(
    repos: Repos,
    tx: broadcast::Sender<EventEnvelope>,
    retry: Arc<Notify>,
) -> PendingEventsWorker {
    let units: Arc<dyn UnitOfWorkFactoryTrait> = Arc::new(AutocommitUnitOfWorkFactory);
    PendingEventsWorker::new(
        MockFactory::over(repos),
        units,
        tx,
        Arc::new(Notify::new()),
        retry,
    )
}

#[tokio::test]
async fn transactional_sink_stores_the_event_and_wakes_the_worker_on_commit() {
    let mut event_repo = MockEventStoreRepoTrait::new();
    event_repo
        .expect_insert_event()
        .withf(|env| env.topic.as_str() == "transfers:started")
        .times(1)
        .returning(|_| Ok(()));
    let wake = Arc::new(Notify::new());
    let woken = wake.notified();
    tokio::pin!(woken);
    woken.as_mut().enable();

    let uow = UnitOfWork::autocommit();
    let sink = TransactionalEventSink::new(&uow, Arc::new(event_repo), None, wake.clone());
    sink.emit_envelope(envelope("transfers:started"))
        .await
        .unwrap();
    uow.commit().await.unwrap();

    tokio::time::timeout(Duration::from_millis(200), woken)
        .await
        .expect("worker woken on commit");
}

#[tokio::test]
async fn worker_creates_deliveries_marks_dispatched_broadcasts_and_wakes_retry() {
    let ev = envelope("transfers:started");
    let ev_id = ev.id.to_string();
    let sub = subscription("sub-1", "http://127.0.0.1:9/hook", None, Some(3));

    let mut repos = Repos::default();
    let claimed = ev.clone();
    repos
        .events
        .expect_claim_pending()
        .times(1)
        .returning(move |_| Ok(vec![claimed.clone()]));
    repos
        .events
        .expect_mark_dispatched()
        .withf(move |ids, _| ids == [ev_id.clone()])
        .times(1)
        .returning(|_, _| Ok(()));
    repos
        .subscriptions
        .expect_get_matching_subscriptions()
        .times(1)
        .returning(move |_, _| Ok(vec![sub.clone()]));
    repos
        .deliveries
        .expect_create_deliveries_batch()
        .withf(|batch| {
            batch.len() == 1
                && batch[0].status == DeliveryStatus::Pending
                && batch[0].attempts == 0
                && batch[0].next_retry_at.is_some()
        })
        .times(1)
        .returning(|_| Ok(()));

    let (tx, mut rx) = broadcast::channel(16);
    let retry = Arc::new(Notify::new());
    let retry_woken = retry.notified();
    tokio::pin!(retry_woken);
    retry_woken.as_mut().enable();

    let worker = worker(repos, tx, retry.clone());
    assert_eq!(worker.process_batch().await.unwrap(), 1);

    let heard = rx.try_recv().expect("broadcast received");
    assert_eq!(heard.id, ev.id);
    tokio::time::timeout(Duration::from_millis(200), retry_woken)
        .await
        .expect("retry worker woken");
}

#[tokio::test]
async fn worker_leaves_events_pending_when_their_deliveries_fail() {
    let ev = envelope("transfers:started");
    let sub = subscription("sub-1", "http://127.0.0.1:9/hook", None, None);

    let mut repos = Repos::default();
    repos
        .events
        .expect_claim_pending()
        .times(1)
        .returning(move |_| Ok(vec![ev.clone()]));
    repos
        .subscriptions
        .expect_get_matching_subscriptions()
        .times(1)
        .returning(move |_, _| Ok(vec![sub.clone()]));
    repos
        .deliveries
        .expect_create_deliveries_batch()
        .times(1)
        .returning(|_| Err(Errors::db("insert delivery failed")));

    let (tx, mut rx) = broadcast::channel(16);
    let worker = worker(repos, tx, Arc::new(Notify::new()));

    assert!(worker.process_batch().await.is_err());
    assert!(rx.try_recv().is_err());
}
