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

//! Transactional outbox worker claiming pending `events` rows, fanning out to SSE and scheduling deliveries.

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use tokio::sync::{Notify, broadcast};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info};
use uuid::Uuid;
use ymir_core::errors::Outcome;
use ymir_data::db::UnitOfWorkFactoryTrait;
use ymir_module_loader::workers::BackgroundWorker;
use ymir_oauth::Owner;

use crate::data::factory::DataFactory;
use crate::entities::delivery::{DeliveryStatus, EventDeliveryRecord};
use crate::entities::envelope::EventEnvelope;
use crate::entities::subscription::SubscriptionRecord;
use crate::entities::topic::Topic;

type BatchSubsCache = Vec<((Owner, Topic), Arc<Vec<SubscriptionRecord>>)>;

/// Claims committed `events` rows (`dispatched_at IS NULL`), creates webhook deliveries and broadcasts.
#[derive(Clone)]
pub struct OutboxDispatcher {
    factory: Arc<dyn DataFactory>,
    uow_factory: Arc<dyn UnitOfWorkFactoryTrait>,
    broadcast_tx: broadcast::Sender<EventEnvelope>,
    outbox_notify: Arc<Notify>,
    retry_notify: Arc<Notify>,
    poll_interval: Duration,
    batch_size: u64,
}

impl OutboxDispatcher {
    /// Default background polling interval and batch size for pending event dispatch.
    pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(2);
    pub const DEFAULT_BATCH_SIZE: u64 = 50;

    /// Builds an outbox dispatcher sharing notification handles with `EventBus` and `RetryWorker`.
    pub fn new(
        factory: Arc<dyn DataFactory>,
        uow_factory: Arc<dyn UnitOfWorkFactoryTrait>,
        broadcast_tx: broadcast::Sender<EventEnvelope>,
        outbox_notify: Arc<Notify>,
        retry_notify: Arc<Notify>,
    ) -> Self {
        Self {
            factory,
            uow_factory,
            broadcast_tx,
            outbox_notify,
            retry_notify,
            poll_interval: Self::DEFAULT_POLL_INTERVAL,
            batch_size: Self::DEFAULT_BATCH_SIZE,
        }
    }

    /// Overrides the periodic fallback sweep interval.
    pub fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval.max(Duration::from_millis(50));
        self
    }

    /// Overrides the maximum number of pending events claimed per transaction.
    pub fn with_batch_size(mut self, batch_size: u64) -> Self {
        self.batch_size = batch_size.max(1);
        self
    }

    /// Claims one batch of pending events, creates deliveries, marks `dispatched_at`, and broadcasts.
    #[tracing::instrument(level = "debug", skip_all, err)]
    pub async fn process_batch(&self) -> Outcome<usize> {
        let uow = self.uow_factory.begin().await?;
        let now = Utc::now();

        let batch_outcome: Outcome<(Vec<EventEnvelope>, bool)> = {
            let scoped = match uow.executor() {
                Some(exec) => self.factory.scoped(exec),
                None => self.factory.clone(),
            };
            let event_repo = scoped.event_repository();
            let sub_repo = scoped.subscription_repository();
            let delivery_repo = scoped.delivery_repository();

            async move {
                let pending = event_repo.claim_pending(self.batch_size).await?;
                if pending.is_empty() {
                    return Ok((Vec::new(), false));
                }

                let mut deliveries = Vec::new();
                let mut sub_cache: BatchSubsCache = Vec::new();
                for envelope in &pending {
                    let matching = match sub_cache.iter().find(|((owner, topic), _)| {
                        owner == &envelope.visibility_owner && topic == &envelope.topic
                    }) {
                        Some((_, cached)) => cached.clone(),
                        None => {
                            let fetched = Arc::new(
                                sub_repo
                                    .get_matching_subscriptions(
                                        &envelope.visibility_owner,
                                        &envelope.topic,
                                    )
                                    .await?,
                            );
                            sub_cache.push((
                                (envelope.visibility_owner.clone(), envelope.topic.clone()),
                                fetched.clone(),
                            ));
                            fetched
                        }
                    };

                    for sub in matching.iter() {
                        deliveries.push(EventDeliveryRecord {
                            id: format!("urn:uuid:{}", Uuid::new_v4()),
                            owner: sub.owner.clone(),
                            event_id: envelope.id.to_string(),
                            subscription_id: sub.id.clone(),
                            status: DeliveryStatus::Pending,
                            attempts: 0,
                            last_attempt_at: None,
                            next_retry_at: Some(now),
                            error_message: None,
                            response_status_code: None,
                            delivered_at: None,
                            created_at: now,
                        });
                    }
                }

                let has_deliveries = !deliveries.is_empty();
                if has_deliveries {
                    delivery_repo.create_deliveries_batch(&deliveries).await?;
                }

                let ids: Vec<String> = pending.iter().map(|e| e.id.to_string()).collect();
                event_repo.mark_dispatched(&ids, now).await?;
                Ok((pending, has_deliveries))
            }
            .await
        };

        match batch_outcome {
            Ok((pending, has_deliveries)) => {
                uow.commit().await?;
                if pending.is_empty() {
                    return Ok(0);
                }
                debug!(
                    count = pending.len(),
                    "Dispatched pending event outbox batch"
                );
                for envelope in &pending {
                    let _ = self.broadcast_tx.send(envelope.clone());
                }
                if has_deliveries {
                    self.retry_notify.notify_one();
                }
                Ok(pending.len())
            }
            Err(err) => {
                let _ = uow.rollback().await;
                Err(err)
            }
        }
    }

    async fn drain_pending(&self) {
        loop {
            match self.process_batch().await {
                Ok(count) if (count as u64) >= self.batch_size => continue,
                Ok(_) => break,
                Err(err) => {
                    error!(error = ?err, "Error dispatching pending events from outbox");
                    break;
                }
            }
        }
    }
}

#[async_trait::async_trait]
impl BackgroundWorker for OutboxDispatcher {
    fn name(&self) -> &'static str {
        "event-outbox-dispatcher"
    }

    async fn run(self: Box<Self>, cancel_token: CancellationToken) -> Outcome<()> {
        info!(
            poll_interval_ms = self.poll_interval.as_millis() as u64,
            "Starting event outbox dispatcher loop"
        );
        let mut ticker = tokio::time::interval(self.poll_interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                _ = cancel_token.cancelled() => {
                    info!("Event outbox dispatcher received cancellation signal, stopping");
                    break;
                }
                _ = self.outbox_notify.notified() => {
                    self.drain_pending().await;
                }
                _ = ticker.tick() => {
                    self.drain_pending().await;
                }
            }
        }
        Ok(())
    }
}
