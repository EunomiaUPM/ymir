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

//! The relay that resends spooled outbox records to Kafka.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use opentelemetry::KeyValue;
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};
use ymir_core::errors::Outcome;
use ymir_module_loader::BackgroundWorker;

use crate::data::repo::traits::EventOutboxRepoTrait;
use crate::entities::EventEnvelope;
use crate::entities::OutboxRecord;

use super::{KAFKA_FAILED, KAFKA_SENT, KafkaMessage, KafkaProducerTrait, KafkaRouting};

/// Replays pending `event_outbox` rows through any [`KafkaProducerTrait`].
#[derive(Clone)]
pub struct KafkaOutboxWorker {
    producer: Arc<dyn KafkaProducerTrait>,
    outbox_repo: Arc<dyn EventOutboxRepoTrait>,
    poll_interval: Duration,
    max_attempts: u32,
}

impl KafkaOutboxWorker {
    /// How often the relay looks for due records.
    pub const POLL_INTERVAL: Duration = Duration::from_secs(5);
    /// Attempts before a record is given up.
    pub const MAX_ATTEMPTS: u32 = 10;

    /// Creates an outbox relay worker for durable Kafka retries.
    pub fn with_producer(
        producer: Arc<dyn KafkaProducerTrait>,
        outbox_repo: Arc<dyn EventOutboxRepoTrait>,
        poll_interval: Duration,
        max_attempts: u32,
    ) -> Self {
        Self {
            producer,
            outbox_repo,
            poll_interval,
            max_attempts: max_attempts.max(1),
        }
    }

    /// Replays one batch of due outbox records; returns number successfully delivered.
    pub async fn poll_once(&self) -> Outcome<usize> {
        let due = self.outbox_repo.get_due_pending(Utc::now(), 50).await?;
        let mut delivered = 0usize;
        for record in due {
            if self.relay_record(record).await {
                delivered += 1;
            }
        }
        Ok(delivered)
    }

    async fn relay_record(&self, record: OutboxRecord) -> bool {
        let payload = match serde_json::to_vec(&record.envelope_json) {
            Ok(bytes) => bytes,
            Err(err) => {
                let _ = self
                    .outbox_repo
                    .mark_dead_letter(&record.id, record.attempts + 1, &err.to_string())
                    .await;
                return false;
            }
        };

        let headers = serde_json::from_value::<EventEnvelope>(record.envelope_json.clone())
            .map(|env| KafkaRouting::build_headers(&env))
            .unwrap_or_default();

        let msg = KafkaMessage {
            topic: record.destination.clone(),
            key: record.partition_key.clone(),
            payload,
            headers,
        };

        let next_attempt = record.attempts + 1;
        match self.producer.produce(msg).await {
            Ok(()) => {
                KAFKA_SENT.add(1, &[KeyValue::new("kafka.topic", record.destination)]);
                let _ = self
                    .outbox_repo
                    .mark_delivered(&record.id, next_attempt)
                    .await;
                true
            }
            Err(err) => {
                KAFKA_FAILED.add(
                    1,
                    &[KeyValue::new("kafka.topic", record.destination.clone())],
                );
                if next_attempt >= self.max_attempts {
                    let _ = self
                        .outbox_repo
                        .mark_dead_letter(&record.id, next_attempt, err.reason())
                        .await;
                } else {
                    let retry_at = KafkaRouting::next_backoff(Utc::now(), next_attempt);
                    let _ = self
                        .outbox_repo
                        .reschedule(&record.id, next_attempt, retry_at, err.reason())
                        .await;
                }
                false
            }
        }
    }
}

#[async_trait]
impl BackgroundWorker for KafkaOutboxWorker {
    fn name(&self) -> &'static str {
        "kafka-event-outbox"
    }

    async fn run(self: Box<Self>, token: CancellationToken) -> Outcome<()> {
        info!(
            interval_secs = self.poll_interval.as_secs(),
            "Kafka outbox worker started"
        );
        loop {
            tokio::select! {
                _ = token.cancelled() => {
                    info!("Kafka outbox worker shutting down");
                    return Ok(());
                }
                _ = tokio::time::sleep(self.poll_interval) => {
                    match self.poll_once().await {
                        Ok(count) if count > 0 => {
                            debug!(replayed = count, "Kafka outbox batch replayed");
                        }
                        Ok(_) => {}
                        Err(err) => {
                            warn!(error = ?err, "Kafka outbox poll failed");
                        }
                    }
                }
            }
        }
    }
}
