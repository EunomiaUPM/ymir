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

//! Unit tests for [`OutboxSink`] and [`OutboxDispatcher`] using mocked repositories.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::{Notify, broadcast};
use ymir_core::errors::Errors;
use ymir_data::db::{AutocommitUnitOfWorkFactory, Executor, UnitOfWorkFactoryTrait};
use ymir_events::data::factory::DataFactory;
use ymir_events::data::repo::{
    DeliveryStatus, EventDeadLetterRepo, EventDeliveryRepo, EventOutboxRepo, EventStoreRepo,
    EventSubscriptionRepo, MockEventDeadLetterRepo, MockEventDeliveryRepo, MockEventOutboxRepo,
    MockEventStoreRepo, MockEventSubscriptionRepo,
};
use ymir_events::{EventEnvelope, EventSinkTrait, OutboxDispatcher, OutboxSink};

use crate::support::fixtures::{envelope, subscription};

#[derive(Clone)]
struct MockFactory {
    events: Arc<dyn EventStoreRepo>,
    subscriptions: Arc<dyn EventSubscriptionRepo>,
    deliveries: Arc<dyn EventDeliveryRepo>,
    dead_letters: Arc<dyn EventDeadLetterRepo>,
    outbox: Arc<dyn EventOutboxRepo>,
}

impl DataFactory for MockFactory {
    fn event_repository(&self) -> Arc<dyn EventStoreRepo> {
        self.events.clone()
    }

    fn subscription_repository(&self) -> Arc<dyn EventSubscriptionRepo> {
        self.subscriptions.clone()
    }

    fn delivery_repository(&self) -> Arc<dyn EventDeliveryRepo> {
        self.deliveries.clone()
    }

    fn dlq_repository(&self) -> Arc<dyn EventDeadLetterRepo> {
        self.dead_letters.clone()
    }

    fn outbox_repository(&self) -> Arc<dyn EventOutboxRepo> {
        self.outbox.clone()
    }

    fn scoped(&self, _exec: &Executor) -> Arc<dyn DataFactory> {
        Arc::new(self.clone())
    }
}

/// OutboxSink persists undispatched envelopes and flips the commit notification flag.
#[tokio::test]
async fn outbox_sink_persists_envelope_and_marks_emitted_flag() {
    let mut event_repo = MockEventStoreRepo::new();
    event_repo
        .expect_insert_event()
        .withf(|env| env.topic.as_str() == "transfers:started")
        .times(1)
        .returning(|_| Ok(()));

    let emitted = Arc::new(AtomicBool::new(false));
    let sink = OutboxSink::new(Arc::new(event_repo), None, emitted.clone());

    assert!(!emitted.load(Ordering::Acquire));
    sink.emit_envelope(envelope("transfers:started"))
        .await
        .unwrap();
    assert!(emitted.load(Ordering::Acquire));
}

/// OutboxDispatcher claims pending events, schedules deliveries, marks dispatched, broadcasts and wakes retry.
#[tokio::test]
async fn outbox_dispatcher_claims_creates_deliveries_marks_dispatched_and_broadcasts() {
    let ev = envelope("transfers:started");
    let ev_id = ev.id.to_string();
    let sub = subscription("sub-1", "http://127.0.0.1:9/hook", None, Some(3));

    let mut events = MockEventStoreRepo::new();
    let claimed = ev.clone();
    events
        .expect_claim_pending()
        .times(1)
        .returning(move |_| Ok(vec![claimed.clone()]));
    events
        .expect_mark_dispatched()
        .withf(move |ids, _| ids == [ev_id.clone()])
        .times(1)
        .returning(|_, _| Ok(()));

    let mut subs = MockEventSubscriptionRepo::new();
    subs.expect_get_matching_subscriptions()
        .times(1)
        .returning(move |_, _| Ok(vec![sub.clone()]));

    let mut deliveries = MockEventDeliveryRepo::new();
    deliveries
        .expect_create_deliveries_batch()
        .withf(|batch| {
            batch.len() == 1
                && batch[0].status == DeliveryStatus::Pending
                && batch[0].attempts == 0
                && batch[0].next_retry_at.is_some()
        })
        .times(1)
        .returning(|_| Ok(()));

    let factory: Arc<dyn DataFactory> = Arc::new(MockFactory {
        events: Arc::new(events),
        subscriptions: Arc::new(subs),
        deliveries: Arc::new(deliveries),
        dead_letters: Arc::new(MockEventDeadLetterRepo::new()),
        outbox: Arc::new(MockEventOutboxRepo::new()),
    });
    let uow_factory: Arc<dyn UnitOfWorkFactoryTrait> = Arc::new(AutocommitUnitOfWorkFactory);
    let (tx, mut rx) = broadcast::channel::<EventEnvelope>(16);
    let outbox_notify = Arc::new(Notify::new());
    let retry_notify = Arc::new(Notify::new());

    let dispatcher = OutboxDispatcher::new(
        factory,
        uow_factory,
        tx,
        outbox_notify,
        retry_notify.clone(),
    );

    let notified_fut = retry_notify.notified();
    tokio::pin!(notified_fut);
    notified_fut.as_mut().enable();

    let count = dispatcher.process_batch().await.unwrap();
    assert_eq!(count, 1);

    let heard = rx.try_recv().expect("broadcast received");
    assert_eq!(heard.id, ev.id);
    tokio::time::timeout(Duration::from_millis(200), notified_fut)
        .await
        .expect("retry_notify woken");
}

/// If creating deliveries fails, OutboxDispatcher aborts without marking events dispatched or broadcasting.
#[tokio::test]
async fn outbox_dispatcher_does_not_mark_dispatched_when_delivery_insert_fails() {
    let ev = envelope("transfers:started");
    let sub = subscription("sub-1", "http://127.0.0.1:9/hook", None, None);

    let mut events = MockEventStoreRepo::new();
    events
        .expect_claim_pending()
        .times(1)
        .returning(move |_| Ok(vec![ev.clone()]));
    // `mark_dispatched` has zero expectations: calling it would panic the mock.

    let mut subs = MockEventSubscriptionRepo::new();
    subs.expect_get_matching_subscriptions()
        .times(1)
        .returning(move |_, _| Ok(vec![sub.clone()]));

    let mut deliveries = MockEventDeliveryRepo::new();
    deliveries
        .expect_create_deliveries_batch()
        .times(1)
        .returning(|_| Err(Errors::db("insert delivery failed", None)));

    let factory: Arc<dyn DataFactory> = Arc::new(MockFactory {
        events: Arc::new(events),
        subscriptions: Arc::new(subs),
        deliveries: Arc::new(deliveries),
        dead_letters: Arc::new(MockEventDeadLetterRepo::new()),
        outbox: Arc::new(MockEventOutboxRepo::new()),
    });
    let uow_factory: Arc<dyn UnitOfWorkFactoryTrait> = Arc::new(AutocommitUnitOfWorkFactory);
    let (tx, mut rx) = broadcast::channel::<EventEnvelope>(16);

    let dispatcher = OutboxDispatcher::new(
        factory,
        uow_factory,
        tx,
        Arc::new(Notify::new()),
        Arc::new(Notify::new()),
    );

    assert!(dispatcher.process_batch().await.is_err());
    assert!(rx.try_recv().is_err());
}
