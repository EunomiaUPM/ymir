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

//! The Kafka sink: sends without blocking, and spools durable events to the outbox on failure.

use std::sync::Arc;

use crate::config::{KafkaEventsConfig, KafkaFailureMode};
use async_trait::async_trait;
use chrono::Utc;
use opentelemetry::KeyValue;
use tokio::sync::Semaphore;
use tracing::warn;
use uuid::Uuid;
use ymir_core::errors::Outcome;

use crate::data::repo::traits::EventOutboxRepoTrait;
use crate::entities::{DeliveryClass, EventEnvelope};
use crate::entities::{OutboxRecord, OutboxStatus};
use crate::services::event_sink::EventSinkTrait;

use super::{
    KAFKA_FAILED, KAFKA_SENT, KAFKA_SPOOLED, KafkaMessage, KafkaProducerTrait, KafkaRouting,
};

/// Non-blocking Kafka event sink supporting `BestEffortWithMetrics` and `OutboxRelay`.
#[derive(Clone)]
pub struct KafkaEventSink {
    config: KafkaEventsConfig,
    producer: Arc<dyn KafkaProducerTrait>,
    outbox_repo: Option<Arc<dyn EventOutboxRepoTrait>>,
    permits: Arc<Semaphore>,
}

impl KafkaEventSink {
    /// Builds a sink wrapping any `KafkaProducerTrait` (usable in tests without `rdkafka`).
    pub fn with_producer(
        config: KafkaEventsConfig,
        producer: Arc<dyn KafkaProducerTrait>,
        outbox_repo: Option<Arc<dyn EventOutboxRepoTrait>>,
    ) -> Self {
        let capacity = config.queue_capacity.max(16);
        Self {
            config,
            producer,
            outbox_repo,
            permits: Arc::new(Semaphore::new(capacity)),
        }
    }

    /// Produces `envelope` synchronously inside the current future, spooling failures if configured.
    pub async fn deliver_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        let message = KafkaRouting::build_message(&self.config, &envelope)?;
        Self::dispatch_message(
            self.producer.as_ref(),
            self.config.failure_mode,
            self.outbox_repo.as_deref(),
            &envelope,
            message,
        )
        .await
    }

    async fn dispatch_message(
        producer: &dyn KafkaProducerTrait,
        failure_mode: KafkaFailureMode,
        outbox_repo: Option<&dyn EventOutboxRepoTrait>,
        envelope: &EventEnvelope,
        message: KafkaMessage,
    ) -> Outcome<()> {
        let topic = message.topic.clone();
        let key = message.key.clone();
        match producer.produce(message).await {
            Ok(()) => {
                KAFKA_SENT.add(1, &[KeyValue::new("kafka.topic", topic)]);
                Ok(())
            }
            Err(err) => {
                KAFKA_FAILED.add(1, &[KeyValue::new("kafka.topic", topic.clone())]);
                warn!(
                    topic = %topic,
                    event_id = %envelope.id,
                    error = %err.reason(),
                    "Kafka event delivery failed"
                );
                Self::maybe_spool_outbox(
                    failure_mode,
                    outbox_repo,
                    envelope,
                    &topic,
                    &key,
                    err.reason(),
                )
                .await;
                Err(err)
            }
        }
    }

    async fn maybe_spool_outbox(
        failure_mode: KafkaFailureMode,
        outbox_repo: Option<&dyn EventOutboxRepoTrait>,
        envelope: &EventEnvelope,
        topic: &str,
        key: &str,
        reason: &str,
    ) {
        if failure_mode != KafkaFailureMode::OutboxRelay
            || envelope.delivery_class != DeliveryClass::AuditDurable
        {
            return;
        }
        let Some(repo) = outbox_repo else {
            return;
        };
        let Ok(envelope_json) = serde_json::to_value(envelope) else {
            return;
        };
        let now = Utc::now();
        let record = OutboxRecord {
            id: format!("urn:uuid:{}", Uuid::new_v4()),
            sink_name: "kafka".to_string(),
            event_id: envelope.id.to_string(),
            destination: topic.to_string(),
            partition_key: key.to_string(),
            envelope_json,
            attempts: 1,
            next_retry_at: KafkaRouting::next_backoff(now, 1),
            last_error: Some(reason.to_string()),
            status: OutboxStatus::Pending,
            created_at: now,
            delivered_at: None,
        };
        if let Err(err) = repo.enqueue(&record).await {
            warn!(event_id = %envelope.id, error = ?err, "Failed to spool Kafka event to outbox");
        } else {
            KAFKA_SPOOLED.add(1, &[KeyValue::new("kafka.topic", topic.to_string())]);
        }
    }
}

#[async_trait]
impl EventSinkTrait for KafkaEventSink {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        let message = match KafkaRouting::build_message(&self.config, &envelope) {
            Ok(msg) => msg,
            Err(err) => {
                warn!(event_id = %envelope.id, error = %err.reason(), "Failed to serialize Kafka event");
                return Ok(());
            }
        };

        let Ok(permit) = self.permits.clone().try_acquire_owned() else {
            KAFKA_FAILED.add(1, &[KeyValue::new("kafka.topic", message.topic.clone())]);
            warn!(
                topic = %message.topic,
                event_id = %envelope.id,
                "Kafka async queue saturated; applying failure mode"
            );
            Self::maybe_spool_outbox(
                self.config.failure_mode,
                self.outbox_repo.as_deref(),
                &envelope,
                &message.topic,
                &message.key,
                "kafka async queue saturated",
            )
            .await;
            return Ok(());
        };

        let producer = self.producer.clone();
        let failure_mode = self.config.failure_mode;
        let outbox_repo = self.outbox_repo.clone();
        tokio::spawn(async move {
            let _permit = permit;
            let _ = Self::dispatch_message(
                producer.as_ref(),
                failure_mode,
                outbox_repo.as_deref(),
                &envelope,
                message,
            )
            .await;
        });
        Ok(())
    }
}
