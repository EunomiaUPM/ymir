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

//! Topic, key and headers of each Kafka message, from the config and the envelope.

use crate::config::{KafkaEventsConfig, KafkaKeyStrategy, KafkaTopicStrategy};
use chrono::{DateTime, Utc};
use ymir_core::errors::{Errors, Outcome};

use crate::entities::EventEnvelope;

use super::KafkaMessage;

/// Pure topic, key and header derivation independent of `rdkafka`.
pub struct KafkaRouting;

impl KafkaRouting {
    /// Resolves destination Kafka topic from `config.topic_strategy` and `envelope`.
    pub fn resolve_topic(config: &KafkaEventsConfig, envelope: &EventEnvelope) -> String {
        match config.topic_strategy {
            KafkaTopicStrategy::Single => config.topic.clone(),
            KafkaTopicStrategy::ByDomain => {
                let first = envelope
                    .topic
                    .segments()
                    .into_iter()
                    .next()
                    .unwrap_or("general");
                let slug = Self::sanitize_segment(first);
                format!("{}.{}", config.topic_prefix, slug)
            }
            KafkaTopicStrategy::ByCategory => {
                format!(
                    "{}.{}",
                    config.topic_prefix,
                    envelope.event_type.as_kebab_str()
                )
            }
        }
    }

    /// Resolves Kafka partition key from `config.key_strategy` and `envelope`.
    pub fn resolve_key(config: &KafkaEventsConfig, envelope: &EventEnvelope) -> String {
        match config.key_strategy {
            KafkaKeyStrategy::CorrelationOrSubject => envelope
                .correlation
                .correlation_id
                .clone()
                .or_else(|| {
                    envelope
                        .correlation
                        .flow_refs
                        .primary_correlation()
                        .map(ToOwned::to_owned)
                })
                .or_else(|| envelope.subject.as_ref().map(|s| s.id.clone()))
                .unwrap_or_else(|| envelope.id.to_string()),
            KafkaKeyStrategy::ParticipantId => envelope
                .source
                .participant_id
                .clone()
                .unwrap_or_else(|| envelope.id.to_string()),
            KafkaKeyStrategy::EventId => envelope.id.to_string(),
        }
    }

    /// Builds normalized metadata headers attached to each Kafka message.
    pub fn build_headers(envelope: &EventEnvelope) -> Vec<(String, String)> {
        let mut headers = vec![
            ("spec_version".to_string(), envelope.spec_version.clone()),
            ("topic".to_string(), envelope.topic.as_str().to_string()),
            (
                "event_type".to_string(),
                envelope.event_type.as_str().to_string(),
            ),
            (
                "severity".to_string(),
                envelope.severity.as_str().to_string(),
            ),
            ("payload_type".to_string(), envelope.payload_type.clone()),
            (
                "delivery_class".to_string(),
                envelope.delivery_class.as_str().to_string(),
            ),
            (
                "payload_digest".to_string(),
                envelope.integrity.payload_digest.clone(),
            ),
            ("service".to_string(), envelope.source.service.clone()),
        ];

        Self::push_opt(
            &mut headers,
            "outcome",
            envelope.outcome.map(|o| o.to_string()),
        );
        Self::push_opt(
            &mut headers,
            "dataspace_id",
            envelope.source.dataspace_id.clone(),
        );
        Self::push_opt(
            &mut headers,
            "participant_id",
            envelope.source.participant_id.clone(),
        );
        Self::push_opt(
            &mut headers,
            "correlation_id",
            envelope.correlation.correlation_id.clone(),
        );
        Self::push_opt(
            &mut headers,
            "traceparent",
            envelope.correlation.trace_context.clone(),
        );
        headers
    }

    /// Constructs a [`KafkaMessage`] containing serialized JSON envelope and routing metadata.
    pub fn build_message(
        config: &KafkaEventsConfig,
        envelope: &EventEnvelope,
    ) -> Outcome<KafkaMessage> {
        let payload = serde_json::to_vec(envelope).map_err(|e| Errors::parse(e.to_string()))?;
        Ok(KafkaMessage {
            topic: Self::resolve_topic(config, envelope),
            key: Self::resolve_key(config, envelope),
            payload,
            headers: Self::build_headers(envelope),
        })
    }

    /// Computes exponential retry timestamp bounded at one hour for outbox backoff.
    pub fn next_backoff(now: DateTime<Utc>, attempts: u32) -> DateTime<Utc> {
        let exp = attempts.saturating_sub(1).min(10);
        let secs = (5_i64.saturating_mul(1_i64 << exp)).min(3600);
        now + chrono::Duration::seconds(secs)
    }

    fn sanitize_segment(raw: &str) -> String {
        let cleaned: String = raw
            .trim()
            .to_ascii_lowercase()
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                    ch
                } else {
                    '-'
                }
            })
            .collect();
        if cleaned.is_empty() {
            "general".to_string()
        } else {
            cleaned
        }
    }

    fn push_opt(headers: &mut Vec<(String, String)>, key: &'static str, val: Option<String>) {
        if let Some(v) = val.filter(|s| !s.is_empty()) {
            headers.push((key.to_string(), v));
        }
    }
}
