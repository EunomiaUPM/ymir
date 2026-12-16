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

//! One webhook attempt and what its answer leads to: delivered, retried later or dead letter.

use std::sync::Arc;

use chrono::Utc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::data::repo::traits::{EventDeadLetterRepoTrait, EventDeliveryRepoTrait};
use crate::entities::{DeadLetterRecord, DeadLetterStatus, EventEnvelope, SubscriptionRecord};
use crate::services::event_bus::{EventDispatcher, RetryPolicy};

/// Sends one attempt of a delivery and records its result; shared by the bus and the worker.
#[derive(Clone)]
pub(super) struct Deliverer {
    dispatcher: Arc<EventDispatcher>,
    delivery_repo: Arc<dyn EventDeliveryRepoTrait>,
    dlq_repo: Arc<dyn EventDeadLetterRepoTrait>,
    policy: RetryPolicy,
}

/// Why an attempt did not deliver.
struct Failure {
    message: String,
    status_code: Option<u16>,
    retryable: bool,
}

impl Deliverer {
    pub(super) fn new(
        dispatcher: Arc<EventDispatcher>,
        delivery_repo: Arc<dyn EventDeliveryRepoTrait>,
        dlq_repo: Arc<dyn EventDeadLetterRepoTrait>,
        policy: RetryPolicy,
    ) -> Self {
        Self {
            dispatcher,
            delivery_repo,
            dlq_repo,
            policy,
        }
    }

    pub(super) fn dispatcher(&self) -> Arc<EventDispatcher> {
        self.dispatcher.clone()
    }

    /// Attempt number `attempt` of `delivery_id` of `event` to `sub`.
    pub(super) async fn attempt(
        &self,
        delivery_id: &str,
        attempt: u32,
        event: &EventEnvelope,
        sub: &SubscriptionRecord,
    ) {
        let answer = self
            .dispatcher
            .dispatch(
                &sub.callback_address,
                event,
                sub.delivery_format,
                sub.secret.as_ref().map(|s| s.expose().as_str()),
                sub.headers.as_ref(),
            )
            .await;
        let failure = match answer {
            Ok(status) if status.is_success() => {
                info!(delivery_id, attempt, status = %status, "Webhook delivered");
                let _ = self
                    .delivery_repo
                    .mark_delivered(delivery_id, attempt, status.as_u16())
                    .await;
                return;
            }
            Ok(status) => Failure {
                message: format!("HTTP {status}"),
                status_code: Some(status.as_u16()),
                retryable: RetryPolicy::is_retryable_status(status.as_u16()),
            },
            Err(message) => Failure {
                message,
                status_code: None,
                retryable: true,
            },
        };
        self.failed(delivery_id, attempt, event, sub, failure).await;
    }

    /// Schedules the next attempt, or gives up when the failure is permanent or the last one.
    async fn failed(
        &self,
        delivery_id: &str,
        attempt: u32,
        event: &EventEnvelope,
        sub: &SubscriptionRecord,
        failure: Failure,
    ) {
        let limit = sub.retry_limit.unwrap_or(self.policy.max_attempts);
        let next_retry = (failure.retryable && attempt < limit)
            .then(|| self.policy.calculate_next_retry(attempt));
        let _ = self
            .delivery_repo
            .record_failed_attempt(
                delivery_id,
                attempt,
                next_retry,
                &failure.message,
                failure.status_code,
            )
            .await;
        match next_retry {
            Some(next_retry) => {
                warn!(delivery_id, attempt, next_retry = %next_retry, error = %failure.message, "Webhook failed, retrying later");
            }
            None => {
                error!(delivery_id, attempt, error = %failure.message, "Webhook gave up, moving to the dead letter queue");
                self.dead_letter(delivery_id, attempt, event, sub, failure.message)
                    .await;
            }
        }
    }

    async fn dead_letter(
        &self,
        delivery_id: &str,
        attempts: u32,
        event: &EventEnvelope,
        sub: &SubscriptionRecord,
        error_message: String,
    ) {
        let _ = self.delivery_repo.mark_dead_letter(delivery_id).await;
        let record = DeadLetterRecord {
            id: format!("urn:uuid:{}", Uuid::new_v4()),
            owner: sub.owner.clone(),
            delivery_id: Some(delivery_id.to_string()),
            event_id: event.id.to_string(),
            subscription_id: sub.id.clone(),
            topic: event.topic.to_string(),
            callback_address: sub.callback_address.clone(),
            payload: event.payload.clone(),
            error_message,
            attempts,
            status: DeadLetterStatus::Unresolved,
            failed_at: Utc::now(),
            replayed_at: None,
        };
        let _ = self.dlq_repo.create_dead_letter(&record).await;
    }
}
