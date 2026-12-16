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

//! The bus itself.

use std::str::FromStr;
use std::sync::Arc;

use crate::config::EventNodeIdentity;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
#[cfg(feature = "sea-orm")]
use tokio::sync::Notify;
use tokio::sync::broadcast;
use tracing::{Instrument, error, info};
use urn::Urn;
use uuid::Uuid;
use ymir_core::errors::{Errors, Outcome, PetitionFailure};
use ymir_data::paginated_spec::{Cursor, Page, Sort};
#[cfg(feature = "sea-orm")]
use ymir_data::repo::sea_orm::UnitOfWork;
use ymir_oauth::OwnerScope;

#[cfg(feature = "sea-orm")]
use crate::data::DataFactoryTrait;
use crate::data::repo::traits::{
    EventDeadLetterRepoTrait, EventDeliveryRepoTrait, EventStoreRepoTrait,
    EventSubscriptionRepoTrait,
};
use crate::entities::{
    DeadLetterFilter, DeadLetterStatus, DeliveryStatus, EventContext, EventDeliveryRecord,
    EventEnvelope, EventPayloadTrait, EventSource, SubscriptionRecord,
};
use crate::services::event_bus::deliverer::Deliverer;
use crate::services::event_bus::deliveries::{Subscribers, pending_delivery, subscribers};
use crate::services::event_bus::{EventDispatcher, RetryPolicy};
use crate::services::event_sink::EventSinkTrait;
#[cfg(feature = "sea-orm")]
use crate::services::event_sink::TransactionalEventSink;

/// Where the bus leaves stored events for the pending-events worker, and how it wakes it.
#[cfg(feature = "sea-orm")]
#[derive(Clone)]
struct OutboxRuntime {
    factory: Arc<dyn DataFactoryTrait>,
    notify: Arc<Notify>,
}

/// The bus: stores every event, broadcasts it in-process and delivers it to matching webhooks.
#[derive(Clone)]
pub struct EventBus {
    event_repo: Arc<dyn EventStoreRepoTrait>,
    subscription_repo: Arc<dyn EventSubscriptionRepoTrait>,
    delivery_repo: Arc<dyn EventDeliveryRepoTrait>,
    dlq_repo: Arc<dyn EventDeadLetterRepoTrait>,
    deliverer: Deliverer,
    policy: RetryPolicy,
    broadcast_tx: broadcast::Sender<EventEnvelope>,
    node_identity: Option<Arc<EventNodeIdentity>>,
    #[cfg(feature = "sea-orm")]
    outbox: Option<OutboxRuntime>,
}

impl EventBus {
    pub fn new(
        event_repo: Arc<dyn EventStoreRepoTrait>,
        subscription_repo: Arc<dyn EventSubscriptionRepoTrait>,
        delivery_repo: Arc<dyn EventDeliveryRepoTrait>,
        dlq_repo: Arc<dyn EventDeadLetterRepoTrait>,
        policy: RetryPolicy,
        broadcast_capacity: usize,
    ) -> Self {
        let dispatcher = Arc::new(EventDispatcher::new(policy.timeout()));
        let deliverer = Deliverer::new(
            dispatcher,
            delivery_repo.clone(),
            dlq_repo.clone(),
            policy.clone(),
        );
        let (broadcast_tx, _) = broadcast::channel(broadcast_capacity.max(16));

        Self {
            event_repo,
            subscription_repo,
            delivery_repo,
            dlq_repo,
            deliverer,
            policy,
            broadcast_tx,
            node_identity: None,
            #[cfg(feature = "sea-orm")]
            outbox: None,
        }
    }

    /// Leaves every stored event to the [`PendingEventsWorker`](super::PendingEventsWorker), woken
    /// through `notify`, instead of delivering it from `publish`.
    #[cfg(feature = "sea-orm")]
    pub fn with_outbox(mut self, factory: Arc<dyn DataFactoryTrait>, notify: Arc<Notify>) -> Self {
        self.outbox = Some(OutboxRuntime { factory, notify });
        self
    }

    /// The in-process broadcast, for whoever announces the events the bus did not deliver itself.
    pub fn broadcast_sender(&self) -> broadcast::Sender<EventEnvelope> {
        self.broadcast_tx.clone()
    }

    /// Attaches a runtime node identity stamped onto every envelope passing through this bus.
    pub fn with_node_identity(mut self, identity: Arc<EventNodeIdentity>) -> Self {
        self.node_identity = Some(identity);
        self
    }

    /// Returns the attached runtime node identity when configured.
    pub fn node_identity(&self) -> Option<&Arc<EventNodeIdentity>> {
        self.node_identity.as_ref()
    }

    // Build a delivery failure carrying the callback endpoint that rejected the event.
    fn dispatch_error(callback_address: &str, reason: impl Into<String>) -> Errors {
        Errors::petition(callback_address, "POST", PetitionFailure::Network, reason)
    }

    /// Builds a canonical envelope from `payload` and `ctx`, stamps identity, and publishes it.
    pub async fn publish_typed<P: EventPayloadTrait>(
        &self,
        ctx: &EventContext,
        payload: &P,
    ) -> Outcome<EventEnvelope> {
        let envelope = payload.to_envelope(ctx, EventSource::for_crate(P::CRATE_NAME))?;
        self.publish(envelope).await
    }

    pub fn policy(&self) -> &RetryPolicy {
        &self.policy
    }

    pub fn event_repo(&self) -> Arc<dyn EventStoreRepoTrait> {
        self.event_repo.clone()
    }

    pub fn subscription_repo(&self) -> Arc<dyn EventSubscriptionRepoTrait> {
        self.subscription_repo.clone()
    }

    pub fn delivery_repo(&self) -> Arc<dyn EventDeliveryRepoTrait> {
        self.delivery_repo.clone()
    }

    pub fn dlq_repo(&self) -> Arc<dyn EventDeadLetterRepoTrait> {
        self.dlq_repo.clone()
    }

    pub fn dispatcher(&self) -> Arc<EventDispatcher> {
        self.deliverer.dispatcher()
    }

    /// Replay a single dead letter record in `scope` by ID.
    #[tracing::instrument(level = "info", skip_all, err)]
    pub async fn replay_dead_letter(
        &self,
        scope: &OwnerScope,
        dlq_id: &str,
    ) -> Outcome<EventDeliveryRecord> {
        let record = self
            .dlq_repo
            .get_dead_letter(scope, dlq_id)
            .await?
            .ok_or_else(|| Errors::missing_resource(dlq_id, "dead letter not found"))?;

        let event_urn = Urn::from_str(&record.event_id)
            .or_else(|_| Urn::from_str(&format!("urn:uuid:{}", record.event_id)))
            .map_err(|e| Errors::validation(format!("invalid event URN: {e}")))?;

        let stored = self
            .event_repo
            .get_event_by_id(&OwnerScope::All, &event_urn, None)
            .await?
            .ok_or_else(|| Errors::missing_resource(&record.event_id, "event not found"))?;

        let sub = self
            .subscription_repo
            .get_subscription(&OwnerScope::All, &record.subscription_id)
            .await?
            .ok_or_else(|| {
                Errors::missing_resource(&record.subscription_id, "subscription not found")
            })?;

        match self
            .deliverer
            .dispatcher()
            .dispatch(
                &sub.callback_address,
                &stored.envelope,
                sub.delivery_format,
                sub.secret.as_ref().map(|s| s.expose().as_str()),
                sub.headers.as_ref(),
            )
            .await
        {
            Ok(status) if status.is_success() => {
                info!(dlq_id, status = %status, "Dead letter replayed successfully");
                self.dlq_repo.mark_replayed(dlq_id).await?;

                if let Some(delivery_id) = &record.delivery_id {
                    let _ = self
                        .delivery_repo
                        .mark_delivered(delivery_id, record.attempts + 1, status.as_u16())
                        .await;
                }

                let delivery_record = EventDeliveryRecord {
                    id: record
                        .delivery_id
                        .unwrap_or_else(|| format!("urn:uuid:{}", Uuid::new_v4())),
                    owner: record.owner.clone(),
                    event_id: record.event_id,
                    subscription_id: record.subscription_id,
                    status: DeliveryStatus::Delivered,
                    attempts: record.attempts + 1,
                    last_attempt_at: Some(Utc::now()),
                    next_retry_at: None,
                    error_message: None,
                    response_status_code: Some(status.as_u16()),
                    delivered_at: Some(Utc::now()),
                    created_at: record.failed_at,
                };
                Ok(delivery_record)
            }
            Ok(status) => Err(Self::dispatch_error(
                &sub.callback_address,
                format!("replay failed with HTTP {status}"),
            )),
            Err(e) => Err(Self::dispatch_error(&sub.callback_address, e)),
        }
    }

    /// Replay all unresolved dead letter records in `scope` in batches, oldest first.
    #[tracing::instrument(level = "info", skip_all, err)]
    pub async fn replay_all_dead_letters(&self, scope: &OwnerScope) -> Outcome<usize> {
        let filter = DeadLetterFilter {
            status: Some(DeadLetterStatus::Unresolved.as_str().to_string()),
        };
        let mut page = Page::default();
        let mut success_count = 0;

        loop {
            let (dead_letters, _) = self
                .dlq_repo
                .list_dead_letters(scope, &filter, &page, &Sort::CreatedAtAsc)
                .await?;
            let Some(last) = dead_letters.last() else {
                break;
            };
            page.cursor = Some(Cursor::encode(&last.failed_at, &last.id));
            let batch_len = dead_letters.len();

            for dl in dead_letters {
                if self
                    .replay_dead_letter(&OwnerScope::All, &dl.id)
                    .await
                    .is_ok()
                {
                    success_count += 1;
                }
            }

            if batch_len < page.limit as usize {
                break;
            }
        }

        Ok(success_count)
    }

    /// First attempt of a new delivery, in the background under the publisher's span.
    fn spawn_first_attempt(
        &self,
        delivery_id: String,
        event: EventEnvelope,
        sub: SubscriptionRecord,
    ) {
        let deliverer = self.deliverer.clone();
        tokio::spawn(
            async move { deliverer.attempt(&delivery_id, 1, &event, &sub).await }.in_current_span(),
        );
    }

    /// When the worker takes over a first attempt that never recorded a result (the process
    /// stopped meanwhile).
    fn takeover_at(&self) -> DateTime<Utc> {
        let takeover = self.policy.timeout() + self.policy.poll_interval();
        Utc::now() + chrono::Duration::from_std(takeover).unwrap_or_default()
    }

    /// Wakes the pending-events worker and returns `true` when the bus has an outbox, so the
    /// caller leaves the stored events to it.
    fn left_to_outbox(&self) -> bool {
        #[cfg(feature = "sea-orm")]
        if let Some(outbox) = &self.outbox {
            outbox.notify.notify_one();
            return true;
        }
        false
    }

    /// Stores the envelope, broadcasts it and starts a delivery per matching subscription; with an
    /// outbox, only stores it and wakes the pending-events worker.
    #[tracing::instrument(level = "info", skip_all, err)]
    pub async fn publish(&self, mut envelope: EventEnvelope) -> Outcome<EventEnvelope> {
        if let Some(identity) = &self.node_identity {
            envelope.apply_node_identity(&identity.snapshot());
        }

        self.event_repo.insert_event(&envelope).await?;
        if self.left_to_outbox() {
            return Ok(envelope);
        }

        let _ = self.broadcast_tx.send(envelope.clone());

        let matching_subs = self
            .subscription_repo
            .get_matching_subscriptions(&envelope.visibility_owner, &envelope.topic)
            .await?;

        for sub in matching_subs {
            let delivery = pending_delivery(&envelope, &sub, self.takeover_at());
            if let Err(e) = self.delivery_repo.create_delivery(&delivery).await {
                error!(error = ?e, sub_id = %sub.id, "Failed to create delivery record");
                continue;
            }
            self.spawn_first_attempt(delivery.id, envelope.clone(), sub);
        }

        Ok(envelope)
    }

    /// Stores and broadcasts multiple envelopes as one batch.
    #[tracing::instrument(level = "info", skip_all, err)]
    pub async fn publish_batch(
        &self,
        mut envelopes: Vec<EventEnvelope>,
    ) -> Outcome<Vec<EventEnvelope>> {
        if envelopes.len() <= 1 {
            let mut published = Vec::with_capacity(envelopes.len());
            for envelope in envelopes {
                published.push(self.publish(envelope).await?);
            }
            return Ok(published);
        }
        if let Some(identity) = &self.node_identity {
            let snapshot = identity.snapshot();
            for envelope in &mut envelopes {
                envelope.apply_node_identity(&snapshot);
            }
        }
        self.event_repo.insert_events_batch(&envelopes).await?;
        if self.left_to_outbox() {
            return Ok(envelopes);
        }

        let mut known: Vec<Subscribers> = Vec::new();
        let mut first_attempts: Vec<FirstAttempt> = Vec::new();
        for envelope in &envelopes {
            let _ = self.broadcast_tx.send(envelope.clone());
            let subs = subscribers(self.subscription_repo.as_ref(), &mut known, envelope).await?;
            for sub in subs.iter() {
                first_attempts.push(FirstAttempt {
                    delivery: pending_delivery(envelope, sub, self.takeover_at()),
                    event: envelope.clone(),
                    sub: sub.clone(),
                });
            }
        }
        if first_attempts.is_empty() {
            return Ok(envelopes);
        }

        let records: Vec<EventDeliveryRecord> = first_attempts
            .iter()
            .map(|first| first.delivery.clone())
            .collect();
        match self.delivery_repo.create_deliveries_batch(&records).await {
            Ok(()) => {
                for first in first_attempts {
                    self.spawn_first_attempt(first.delivery.id, first.event, first.sub);
                }
            }
            Err(e) => {
                error!(error = ?e, count = records.len(), "Failed to batch create delivery records");
            }
        }
        Ok(envelopes)
    }

    /// New receiver of every envelope published from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<EventEnvelope> {
        self.broadcast_tx.subscribe()
    }
}

/// A delivery to create and attempt once the batch is stored.
struct FirstAttempt {
    delivery: EventDeliveryRecord,
    event: EventEnvelope,
    sub: SubscriptionRecord,
}

#[async_trait]
impl EventSinkTrait for EventBus {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        self.publish(envelope).await?;
        Ok(())
    }

    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        self.publish_batch(envelopes).await?;
        Ok(())
    }

    /// A [`TransactionalEventSink`] on `uow`, when the bus has an outbox.
    #[cfg(feature = "sea-orm")]
    fn within(&self, uow: &UnitOfWork) -> Option<Arc<dyn EventSinkTrait>> {
        let exec = uow.executor()?;
        let outbox = self.outbox.as_ref()?;
        Some(Arc::new(TransactionalEventSink::new(
            uow,
            outbox.factory.scoped(exec).event_repository(),
            self.node_identity.clone(),
            outbox.notify.clone(),
        )))
    }
}
