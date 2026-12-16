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

//! Background hand-out of stored events: their deliveries, the in-process broadcast and the wake-up
//! of the retry worker, once the transaction that stored them commits.

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use tokio::sync::{Notify, broadcast};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info};
use ymir_core::errors::Outcome;
use ymir_data::repo::sea_orm::{UnitOfWork, UnitOfWorkFactoryTrait};
use ymir_module_loader::BackgroundWorker;

use crate::data::DataFactoryTrait;
use crate::data::repo::traits::EventSubscriptionRepoTrait;
use crate::entities::{EventDeliveryRecord, EventEnvelope};
use crate::services::event_bus::deliveries::{Subscribers, pending_delivery, subscribers};

/// Pending events claimed per transaction.
const BATCH: u64 = 50;
/// Sweep for events whose wake-up was missed.
const POLL_INTERVAL: Duration = Duration::from_secs(2);

/// Claims the events not yet dispatched, creates their deliveries and marks them dispatched in one
/// transaction, then broadcasts them and wakes the [`RetryWorker`](super::RetryWorker).
#[derive(Clone)]
pub struct PendingEventsWorker {
    factory: Arc<dyn DataFactoryTrait>,
    units: Arc<dyn UnitOfWorkFactoryTrait>,
    broadcast_tx: broadcast::Sender<EventEnvelope>,
    wake: Arc<Notify>,
    retry_worker: Arc<Notify>,
}

/// The events of one batch and whether any of them got a delivery.
struct DispatchedBatch {
    events: Vec<EventEnvelope>,
    has_deliveries: bool,
}

impl PendingEventsWorker {
    /// The worker woken through `wake` (the bus's outbox), waking the retry worker through
    /// `retry_worker`.
    pub fn new(
        factory: Arc<dyn DataFactoryTrait>,
        units: Arc<dyn UnitOfWorkFactoryTrait>,
        broadcast_tx: broadcast::Sender<EventEnvelope>,
        wake: Arc<Notify>,
        retry_worker: Arc<Notify>,
    ) -> Self {
        Self {
            factory,
            units,
            broadcast_tx,
            wake,
            retry_worker,
        }
    }

    /// Dispatches one batch of pending events and returns how many it took.
    #[tracing::instrument(level = "debug", skip_all, err)]
    pub async fn process_batch(&self) -> Outcome<usize> {
        let uow = self.units.begin().await?;
        match self.dispatch(&uow).await {
            Ok(batch) => {
                uow.commit().await?;
                Ok(self.announce(batch))
            }
            Err(err) => {
                let _ = uow.rollback().await;
                Err(err)
            }
        }
    }

    /// Claims a batch in `uow`, creates its deliveries and marks it dispatched.
    async fn dispatch(&self, uow: &UnitOfWork) -> Outcome<DispatchedBatch> {
        let repos = match uow.executor() {
            Some(exec) => self.factory.scoped(exec),
            None => self.factory.clone(),
        };
        let event_repo = repos.event_repository();
        let events = event_repo.claim_pending(BATCH).await?;
        if events.is_empty() {
            return Ok(DispatchedBatch {
                events,
                has_deliveries: false,
            });
        }
        let deliveries = deliveries_of(repos.subscription_repository().as_ref(), &events).await?;
        let has_deliveries = !deliveries.is_empty();
        if has_deliveries {
            repos
                .delivery_repository()
                .create_deliveries_batch(&deliveries)
                .await?;
        }
        let ids: Vec<String> = events.iter().map(|e| e.id.to_string()).collect();
        event_repo.mark_dispatched(&ids, Utc::now()).await?;
        Ok(DispatchedBatch {
            events,
            has_deliveries,
        })
    }

    /// Broadcasts a committed batch and wakes the retry worker if it has deliveries.
    fn announce(&self, batch: DispatchedBatch) -> usize {
        let count = batch.events.len();
        if count == 0 {
            return 0;
        }
        debug!(count, "Dispatched a batch of pending events");
        for envelope in batch.events {
            let _ = self.broadcast_tx.send(envelope);
        }
        if batch.has_deliveries {
            self.retry_worker.notify_one();
        }
        count
    }

    /// Dispatches batches until one comes back short.
    async fn drain_pending(&self) {
        loop {
            match self.process_batch().await {
                Ok(count) if count as u64 >= BATCH => continue,
                Ok(_) => break,
                Err(err) => {
                    error!(error = ?err, "Error dispatching pending events");
                    break;
                }
            }
        }
    }
}

/// A delivery, due now, of each event to each subscription it matches.
async fn deliveries_of(
    subscription_repo: &dyn EventSubscriptionRepoTrait,
    events: &[EventEnvelope],
) -> Outcome<Vec<EventDeliveryRecord>> {
    let now = Utc::now();
    let mut known: Vec<Subscribers> = Vec::new();
    let mut deliveries = Vec::new();
    for envelope in events {
        let subs = subscribers(subscription_repo, &mut known, envelope).await?;
        for sub in subs.iter() {
            deliveries.push(pending_delivery(envelope, sub, now));
        }
    }
    Ok(deliveries)
}

#[async_trait::async_trait]
impl BackgroundWorker for PendingEventsWorker {
    fn name(&self) -> &'static str {
        "event-pending-dispatch"
    }

    // Dispatches on every wake-up and sweep until cancelled.
    async fn run(self: Box<Self>, cancel_token: CancellationToken) -> Outcome<()> {
        info!(
            poll_interval_ms = POLL_INTERVAL.as_millis() as u64,
            "Starting pending events worker loop"
        );
        let mut ticker = tokio::time::interval(POLL_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = cancel_token.cancelled() => {
                    info!("Pending events worker received cancellation signal, stopping");
                    break;
                }
                _ = self.wake.notified() => self.drain_pending().await,
                _ = ticker.tick() => self.drain_pending().await,
            }
        }
        Ok(())
    }
}
