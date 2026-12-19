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

//! Background retry of failed deliveries.

use std::str::FromStr;
use std::sync::{Arc, LazyLock};

use chrono::Utc;
use futures_util::StreamExt;
use futures_util::stream;
use opentelemetry::global;
use opentelemetry::metrics::Counter;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info, warn};
use urn::Urn;
use ymir_core::errors::Outcome;
use ymir_module_loader::BackgroundWorker;
use ymir_oauth::OwnerScope;

use crate::data::repo::traits::{
    EventDeadLetterRepoTrait, EventDeliveryRepoTrait, EventStoreRepoTrait,
    EventSubscriptionRepoTrait,
};
use crate::entities::{EventDeliveryRecord, EventEnvelope, SubscriptionRecord};
use crate::services::event_bus::deliverer::Deliverer;
use crate::services::event_bus::{EventDispatcher, RetryPolicy};

/// Webhook deliveries picked up for another attempt; resolved after telemetry set-up.
static REDELIVERIES: LazyLock<Counter<u64>> = LazyLock::new(|| {
    global::meter("events")
        .u64_counter("events.redeliveries")
        .build()
});

/// Due deliveries taken per round.
const BATCH: u64 = 50;
/// Webhook requests in flight at once.
const CONCURRENCY: usize = 10;

/// Background worker that retries due deliveries and moves exhausted ones to the dead letter queue.
#[derive(Clone)]
pub struct RetryWorker {
    event_repo: Arc<dyn EventStoreRepoTrait>,
    subscription_repo: Arc<dyn EventSubscriptionRepoTrait>,
    delivery_repo: Arc<dyn EventDeliveryRepoTrait>,
    deliverer: Deliverer,
    policy: RetryPolicy,
    wake: Arc<Notify>,
}

impl RetryWorker {
    pub fn new(
        event_repo: Arc<dyn EventStoreRepoTrait>,
        subscription_repo: Arc<dyn EventSubscriptionRepoTrait>,
        delivery_repo: Arc<dyn EventDeliveryRepoTrait>,
        dlq_repo: Arc<dyn EventDeadLetterRepoTrait>,
        dispatcher: Arc<EventDispatcher>,
        policy: RetryPolicy,
    ) -> Self {
        let deliverer = Deliverer::new(dispatcher, delivery_repo.clone(), dlq_repo, policy.clone());
        Self {
            event_repo,
            subscription_repo,
            delivery_repo,
            deliverer,
            policy,
            wake: Arc::new(Notify::new()),
        }
    }

    /// Wakes the worker through `wake` (new deliveries from the pending-events worker), besides
    /// every `poll_interval`.
    pub fn with_notify(mut self, wake: Arc<Notify>) -> Self {
        self.wake = wake;
        self
    }

    /// Retries up to `BATCH` due deliveries and returns how many it processed.
    #[tracing::instrument(level = "info", skip_all, err)]
    pub async fn process_batch(&self) -> Outcome<usize> {
        let due = self
            .delivery_repo
            .get_due_retries(Utc::now(), BATCH)
            .await?;
        if due.is_empty() {
            return Ok(0);
        }
        let count = due.len();
        debug!(count, "Found due deliveries for retry processing");
        let redelivered = due.iter().filter(|delivery| delivery.attempts > 0).count();
        REDELIVERIES.add(redelivered as u64, &[]);
        stream::iter(due)
            .for_each_concurrent(CONCURRENCY, |delivery| self.retry(delivery))
            .await;
        Ok(count)
    }

    /// Processes batches until one comes back short.
    async fn drain_due(&self) {
        loop {
            match self.process_batch().await {
                Ok(count) if count as u64 >= BATCH => continue,
                Ok(_) => break,
                Err(e) => {
                    error!(error = ?e, "Error during retry worker batch execution");
                    break;
                }
            }
        }
    }

    /// Next attempt of `delivery`, or its end when its event or subscription is gone.
    async fn retry(&self, delivery: EventDeliveryRecord) {
        let Some(event) = self.event_of(&delivery).await else {
            return;
        };
        let Some(sub) = self.subscription_of(&delivery).await else {
            return;
        };
        self.deliverer
            .attempt(&delivery.id, delivery.attempts + 1, &event, &sub)
            .await;
    }

    /// The event to send; `None` if it cannot be loaded now or will never be.
    async fn event_of(&self, delivery: &EventDeliveryRecord) -> Option<EventEnvelope> {
        let urn = Urn::from_str(&delivery.event_id)
            .or_else(|_| Urn::from_str(&format!("urn:uuid:{}", delivery.event_id)));
        let Ok(urn) = urn else {
            warn!(delivery_id = %delivery.id, event_id = %delivery.event_id, "Malformed event id; giving up");
            self.give_up(delivery).await;
            return None;
        };
        match self
            .event_repo
            .get_event_by_id(&OwnerScope::All, &urn, None)
            .await
        {
            Ok(Some(stored)) => Some(stored.envelope),
            Ok(None) => {
                warn!(delivery_id = %delivery.id, event_id = %delivery.event_id, "Event gone; giving up");
                self.give_up(delivery).await;
                None
            }
            Err(e) => {
                error!(error = ?e, delivery_id = %delivery.id, "Failed to load event for retry");
                None
            }
        }
    }

    /// The active subscription to deliver to; `None` if it cannot be loaded now or will never be.
    async fn subscription_of(&self, delivery: &EventDeliveryRecord) -> Option<SubscriptionRecord> {
        match self
            .subscription_repo
            .get_subscription(&OwnerScope::All, &delivery.subscription_id)
            .await
        {
            Ok(Some(sub)) if sub.active => Some(sub),
            Ok(Some(_)) => {
                warn!(delivery_id = %delivery.id, sub_id = %delivery.subscription_id, "Subscription inactive; giving up");
                self.give_up(delivery).await;
                None
            }
            Ok(None) => {
                warn!(delivery_id = %delivery.id, sub_id = %delivery.subscription_id, "Subscription gone; giving up");
                self.give_up(delivery).await;
                None
            }
            Err(e) => {
                error!(error = ?e, delivery_id = %delivery.id, "Failed to load subscription for retry");
                None
            }
        }
    }

    /// Ends a delivery that can never be sent, so it stops coming back every round.
    async fn give_up(&self, delivery: &EventDeliveryRecord) {
        let _ = self.delivery_repo.mark_dead_letter(&delivery.id).await;
    }
}

#[async_trait::async_trait]
impl BackgroundWorker for RetryWorker {
    fn name(&self) -> &'static str {
        "event-retry"
    }

    // Retries due deliveries on every wake-up and tick until cancelled.
    async fn run(self: Box<Self>, cancel_token: CancellationToken) -> Outcome<()> {
        let interval_duration = self.policy.poll_interval();
        info!(
            interval_secs = interval_duration.as_secs(),
            "Starting event bus retry worker loop"
        );
        let mut ticker = tokio::time::interval(interval_duration);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = cancel_token.cancelled() => {
                    info!("Event bus retry worker received cancellation signal, stopping");
                    break;
                }
                _ = self.wake.notified() => self.drain_due().await,
                _ = ticker.tick() => self.drain_due().await,
            }
        }
        Ok(())
    }
}
