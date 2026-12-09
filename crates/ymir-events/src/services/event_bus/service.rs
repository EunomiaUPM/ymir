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

use async_trait::async_trait;
use chrono::Utc;
use tokio::sync::{Notify, broadcast};
use tracing::{Instrument, error, info, warn};
use urn::Urn;
use uuid::Uuid;
use ymir_config::types::EventNodeIdentity;
use ymir_core::errors::{Errors, Outcome, PetitionFailure};
use ymir_core::secret::Secret;
use ymir_data::paginated_spec::{Cursor, Page, Sort};
use ymir_oauth::{Owner, OwnerScope};

use crate::data::factory::DataFactory;
use crate::data::repo::{
    EventDeadLetterRepo, EventDeliveryRepo, EventStoreRepo, EventSubscriptionRepo,
};
use crate::entities::dead_letter::{DeadLetterRecord, DeadLetterStatus};
use crate::entities::delivery::{DeliveryStatus, EventDeliveryRecord};
use crate::entities::envelope::{EventEnvelope, EventSource};
use crate::entities::event::{EventContext, EventPayload};
use crate::entities::queries::DeadLetterFilter;
use crate::entities::subscription::WebhookDeliveryFormat;
use crate::services::event_bus::dispatcher::EventDispatcher;
use crate::services::event_bus::policy::RetryPolicy;
use crate::services::event_bus::{EventBusTrait, EventPublisherTrait};

#[derive(Clone)]
struct OutboxRuntime {
    factory: Arc<dyn DataFactory>,
    notify: Arc<Notify>,
}

/// The bus: stores every event, broadcasts it in-process and delivers it to matching webhooks.
#[derive(Clone)]
pub struct EventBus {
    event_repo: Arc<dyn EventStoreRepo>,
    subscription_repo: Arc<dyn EventSubscriptionRepo>,
    delivery_repo: Arc<dyn EventDeliveryRepo>,
    dlq_repo: Arc<dyn EventDeadLetterRepo>,
    dispatcher: Arc<EventDispatcher>,
    policy: RetryPolicy,
    broadcast_tx: broadcast::Sender<EventEnvelope>,
    node_identity: Option<Arc<EventNodeIdentity>>,
    outbox: Option<OutboxRuntime>,
}

impl EventBus {
    pub fn new(
        event_repo: Arc<dyn EventStoreRepo>,
        subscription_repo: Arc<dyn EventSubscriptionRepo>,
        delivery_repo: Arc<dyn EventDeliveryRepo>,
        dlq_repo: Arc<dyn EventDeadLetterRepo>,
        policy: RetryPolicy,
        broadcast_capacity: usize,
    ) -> Self {
        let dispatcher = Arc::new(EventDispatcher::new(policy.timeout()));
        let (broadcast_tx, _) = broadcast::channel(broadcast_capacity.max(16));

        Self {
            event_repo,
            subscription_repo,
            delivery_repo,
            dlq_repo,
            dispatcher,
            policy,
            broadcast_tx,
            node_identity: None,
            outbox: None,
        }
    }

    /// Enables transactional outbox routing so all publishes fan out through [`OutboxDispatcher`].
    pub fn with_outbox(mut self, factory: Arc<dyn DataFactory>, notify: Arc<Notify>) -> Self {
        self.outbox = Some(OutboxRuntime { factory, notify });
        self
    }

    pub(crate) fn outbox_runtime(&self) -> Option<(Arc<dyn DataFactory>, Arc<Notify>)> {
        self.outbox
            .as_ref()
            .map(|rt| (rt.factory.clone(), rt.notify.clone()))
    }

    /// Clones the in-process broadcast sender for [`OutboxDispatcher`].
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
        Errors::petition(
            callback_address,
            "POST",
            None,
            PetitionFailure::Network,
            reason,
            None,
        )
    }

    /// Builds a canonical envelope from `payload` and `ctx`, stamps identity, and publishes it.
    pub async fn publish_typed<P: EventPayload>(
        &self,
        ctx: &EventContext,
        payload: &P,
    ) -> Outcome<EventEnvelope> {
        let envelope = payload.into_envelope(ctx, EventSource::for_crate(P::CRATE_NAME))?;
        self.publish(envelope).await
    }

    /// Stores the envelope, broadcasts it and starts a delivery per matching subscription.
    pub async fn publish(&self, envelope: EventEnvelope) -> Outcome<EventEnvelope> {
        <Self as EventBusTrait>::publish(self, envelope).await
    }

    /// Stores and broadcasts multiple envelopes as one batch.
    pub async fn publish_batch(
        &self,
        envelopes: Vec<EventEnvelope>,
    ) -> Outcome<Vec<EventEnvelope>> {
        <Self as EventBusTrait>::publish_batch(self, envelopes).await
    }

    /// New receiver of every envelope published from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<EventEnvelope> {
        <Self as EventBusTrait>::subscribe(self)
    }

    pub fn policy(&self) -> &RetryPolicy {
        &self.policy
    }

    pub fn event_repo(&self) -> Arc<dyn EventStoreRepo> {
        self.event_repo.clone()
    }

    pub fn subscription_repo(&self) -> Arc<dyn EventSubscriptionRepo> {
        self.subscription_repo.clone()
    }

    pub fn delivery_repo(&self) -> Arc<dyn EventDeliveryRepo> {
        self.delivery_repo.clone()
    }

    pub fn dlq_repo(&self) -> Arc<dyn EventDeadLetterRepo> {
        self.dlq_repo.clone()
    }

    pub fn dispatcher(&self) -> Arc<EventDispatcher> {
        self.dispatcher.clone()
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
            .ok_or_else(|| Errors::missing_resource(dlq_id, "dead letter not found", None))?;

        let event_urn = Urn::from_str(&record.event_id)
            .or_else(|_| Urn::from_str(&format!("urn:uuid:{}", record.event_id)))
            .map_err(|e| Errors::validation(format!("invalid event URN: {e}"), None))?;

        let stored = self
            .event_repo
            .get_event_by_id(&OwnerScope::All, &event_urn, None)
            .await?
            .ok_or_else(|| Errors::missing_resource(&record.event_id, "event not found", None))?;

        let sub = self
            .subscription_repo
            .get_subscription(&OwnerScope::All, &record.subscription_id)
            .await?
            .ok_or_else(|| {
                Errors::missing_resource(&record.subscription_id, "subscription not found", None)
            })?;

        match self
            .dispatcher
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
            page.cursor = Some(Cursor::encode_composite(&last.failed_at, &last.id));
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

    // Spawn an immediate delivery attempt in a background task.
    #[allow(clippy::too_many_arguments)]
    fn spawn_immediate_dispatch(
        &self,
        delivery_id: String,
        event: EventEnvelope,
        sub_id: String,
        sub_owner: Owner,
        callback_address: String,
        delivery_format: WebhookDeliveryFormat,
        secret: Option<Secret<String>>,
        headers: Option<std::collections::HashMap<String, String>>,
        retry_limit: u32,
    ) {
        let dispatcher = self.dispatcher.clone();
        let delivery_repo = self.delivery_repo.clone();
        let dlq_repo = self.dlq_repo.clone();
        let policy = self.policy.clone();

        // Stays under the publisher's span, so the first attempt joins its trace.
        tokio::spawn(
            async move {
            match dispatcher
                .dispatch(
                    &callback_address,
                    &event,
                    delivery_format,
                    secret.as_ref().map(|s| s.expose().as_str()),
                    headers.as_ref(),
                )
                .await
            {
                Ok(status) if status.is_success() => {
                    info!(delivery_id = %delivery_id, status = %status, "Immediate delivery succeeded");
                    let _ = delivery_repo
                        .mark_delivered(&delivery_id, 1, status.as_u16())
                        .await;
                }
                Ok(status) => {
                    let err_msg = format!("HTTP {status}");
                    let is_retryable = RetryPolicy::is_retryable_status(status.as_u16());
                    if is_retryable && 1 < retry_limit {
                        let next_retry = policy.calculate_next_retry(1);
                        warn!(
                            delivery_id = %delivery_id,
                            next_retry = %next_retry,
                            "Initial delivery attempt failed, scheduling retry"
                        );
                        let _ = delivery_repo
                            .record_failed_attempt(
                                &delivery_id,
                                1,
                                Some(next_retry),
                                &err_msg,
                                Some(status.as_u16()),
                            )
                            .await;
                    } else {
                        error!(delivery_id = %delivery_id, "Delivery failed and non-retryable; sending to DLQ");
                        let _ = delivery_repo
                            .record_failed_attempt(
                                &delivery_id,
                                1,
                                None,
                                &err_msg,
                                Some(status.as_u16()),
                            )
                            .await;
                        let _ = delivery_repo.mark_dead_letter(&delivery_id).await;

                        let dlq_record = DeadLetterRecord {
                            id: format!("urn:uuid:{}", Uuid::new_v4()),
                            owner: sub_owner.clone(),
                            delivery_id: Some(delivery_id),
                            event_id: event.id.to_string(),
                            subscription_id: sub_id,
                            topic: event.topic.to_string(),
                            callback_address,
                            payload: event.payload,
                            error_message: err_msg,
                            attempts: 1,
                            status: DeadLetterStatus::Unresolved,
                            failed_at: Utc::now(),
                            replayed_at: None,
                        };
                        let _ = dlq_repo.create_dead_letter(&dlq_record).await;
                    }
                }
                Err(err_msg) => {
                    if 1 < retry_limit {
                        let next_retry = policy.calculate_next_retry(1);
                        warn!(
                            delivery_id = %delivery_id,
                            next_retry = %next_retry,
                            error = %err_msg,
                            "Initial dispatch error, scheduling retry"
                        );
                        let _ = delivery_repo
                            .record_failed_attempt(
                                &delivery_id,
                                1,
                                Some(next_retry),
                                &err_msg,
                                None,
                            )
                            .await;
                    } else {
                        let _ = delivery_repo
                            .record_failed_attempt(&delivery_id, 1, None, &err_msg, None)
                            .await;
                        let _ = delivery_repo.mark_dead_letter(&delivery_id).await;

                        let dlq_record = DeadLetterRecord {
                            id: format!("urn:uuid:{}", Uuid::new_v4()),
                            owner: sub_owner.clone(),
                            delivery_id: Some(delivery_id),
                            event_id: event.id.to_string(),
                            subscription_id: sub_id,
                            topic: event.topic.to_string(),
                            callback_address,
                            payload: event.payload,
                            error_message: err_msg,
                            attempts: 1,
                            status: DeadLetterStatus::Unresolved,
                            failed_at: Utc::now(),
                            replayed_at: None,
                        };
                        let _ = dlq_repo.create_dead_letter(&dlq_record).await;
                    }
                }
            }
            }
            .in_current_span(),
        );
    }
}

#[async_trait]
impl EventBusTrait for EventBus {
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn publish(&self, mut envelope: EventEnvelope) -> Outcome<EventEnvelope> {
        if let Some(identity) = &self.node_identity {
            envelope.apply_node_identity(&identity.snapshot());
        }

        self.event_repo.insert_event(&envelope).await?;
        if let Some(outbox) = &self.outbox {
            outbox.notify.notify_one();
            return Ok(envelope);
        }

        let _ = self.broadcast_tx.send(envelope.clone());

        let matching_subs = self
            .subscription_repo
            .get_matching_subscriptions(&envelope.visibility_owner, &envelope.topic)
            .await?;

        for sub in matching_subs {
            let delivery_id = format!("urn:uuid:{}", Uuid::new_v4());
            let delivery = EventDeliveryRecord {
                id: delivery_id.clone(),
                owner: sub.owner.clone(),
                event_id: envelope.id.to_string(),
                subscription_id: sub.id.clone(),
                status: DeliveryStatus::Pending,
                attempts: 0,
                last_attempt_at: None,
                next_retry_at: None,
                error_message: None,
                response_status_code: None,
                delivered_at: None,
                created_at: Utc::now(),
            };

            if let Err(e) = self.delivery_repo.create_delivery(&delivery).await {
                error!(error = ?e, sub_id = %sub.id, "Failed to create delivery record");
                continue;
            }

            let retry_limit = sub.retry_limit.unwrap_or(self.policy.max_attempts);
            self.spawn_immediate_dispatch(
                delivery_id,
                envelope.clone(),
                sub.id,
                sub.owner,
                sub.callback_address,
                sub.delivery_format,
                sub.secret,
                sub.headers,
                retry_limit,
            );
        }

        Ok(envelope)
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn publish_batch(
        &self,
        mut envelopes: Vec<EventEnvelope>,
    ) -> Outcome<Vec<EventEnvelope>> {
        if envelopes.is_empty() {
            return Ok(envelopes);
        }
        if envelopes.len() == 1 {
            let one = self.publish(envelopes.into_iter().next().unwrap()).await?;
            return Ok(vec![one]);
        }
        if let Some(identity) = &self.node_identity {
            let snapshot = identity.snapshot();
            for envelope in &mut envelopes {
                envelope.apply_node_identity(&snapshot);
            }
        }
        self.event_repo.insert_events_batch(&envelopes).await?;
        if let Some(outbox) = &self.outbox {
            outbox.notify.notify_one();
            return Ok(envelopes);
        }

        let mut pending_deliveries = Vec::new();
        let mut sub_cache: Vec<((&Owner, &crate::entities::topic::Topic), Arc<Vec<_>>)> =
            Vec::new();
        for envelope in &envelopes {
            let _ = self.broadcast_tx.send(envelope.clone());
            let matching_subs = match sub_cache.iter().find(|((owner, topic), _)| {
                *owner == &envelope.visibility_owner && *topic == &envelope.topic
            }) {
                Some((_, cached)) => cached.clone(),
                None => {
                    let fetched = Arc::new(
                        self.subscription_repo
                            .get_matching_subscriptions(&envelope.visibility_owner, &envelope.topic)
                            .await?,
                    );
                    sub_cache.push((
                        (&envelope.visibility_owner, &envelope.topic),
                        fetched.clone(),
                    ));
                    fetched
                }
            };
            for sub in matching_subs.iter() {
                let delivery = EventDeliveryRecord {
                    id: format!("urn:uuid:{}", Uuid::new_v4()),
                    owner: sub.owner.clone(),
                    event_id: envelope.id.to_string(),
                    subscription_id: sub.id.clone(),
                    status: DeliveryStatus::Pending,
                    attempts: 0,
                    last_attempt_at: None,
                    next_retry_at: None,
                    error_message: None,
                    response_status_code: None,
                    delivered_at: None,
                    created_at: Utc::now(),
                };
                pending_deliveries.push((delivery, envelope.clone(), sub.clone()));
            }
        }

        if !pending_deliveries.is_empty() {
            let records: Vec<EventDeliveryRecord> = pending_deliveries
                .iter()
                .map(|(r, _, _)| r.clone())
                .collect();
            match self.delivery_repo.create_deliveries_batch(&records).await {
                Ok(()) => {
                    for (delivery, envelope, sub) in pending_deliveries {
                        let retry_limit = sub.retry_limit.unwrap_or(self.policy.max_attempts);
                        self.spawn_immediate_dispatch(
                            delivery.id,
                            envelope,
                            sub.id,
                            sub.owner,
                            sub.callback_address,
                            sub.delivery_format,
                            sub.secret,
                            sub.headers,
                            retry_limit,
                        );
                    }
                }
                Err(e) => {
                    error!(error = ?e, count = records.len(), "Failed to batch create delivery records");
                }
            }
        }

        Ok(envelopes)
    }

    fn subscribe(&self) -> broadcast::Receiver<EventEnvelope> {
        self.broadcast_tx.subscribe()
    }
}

#[async_trait]
impl EventPublisherTrait for EventBus {
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn publish_typed<P: EventPayload>(
        &self,
        ctx: &EventContext,
        payload: &P,
    ) -> Outcome<EventEnvelope> {
        EventBus::publish_typed(self, ctx, payload).await
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn emit_raw(&self, envelope: EventEnvelope) -> Outcome<EventEnvelope> {
        self.publish(envelope).await
    }
}
