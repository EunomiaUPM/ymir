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

//! Immutable canonical v2 event envelope shared across storage, webhooks, OTLP and Kafka.

use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use urn::Urn;
use uuid::Uuid;
use ymir_config::types::NodeIdentitySnapshot;
use ymir_oauth::Owner;
use ymir_http::telemetry::TraceParent;

use crate::entities::{
    DeliveryClass, EntityRef, EventActor, EventAttestation, EventCategory, EventCorrelation,
    EventIntegrity, EventOutcome, EventSeverity, EventSource, FlowRefs, Topic,
};

static ENVELOPE_SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// Canonical immutable v2 dataspace event envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub id: Urn,
    pub spec_version: String,
    pub timestamp: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<u64>,
    pub topic: Topic,
    pub event_type: EventCategory,
    pub severity: EventSeverity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<EventOutcome>,
    #[serde(default)]
    pub delivery_class: DeliveryClass,
    pub schema_version: u32,
    pub payload_type: String,
    pub source: EventSource,
    pub actor: EventActor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<EntityRef>,
    #[serde(default)]
    pub correlation: EventCorrelation,
    pub integrity: EventIntegrity,
    pub visibility_owner: Owner,
    pub payload: serde_json::Value,
}

/// Parameters for constructing an `EventEnvelope` with computed digest and defaults.
pub struct EventEnvelopeDraft {
    pub visibility_owner: Owner,
    pub topic: Topic,
    pub event_type: EventCategory,
    pub severity: EventSeverity,
    pub outcome: Option<EventOutcome>,
    pub delivery_class: DeliveryClass,
    pub schema_version: u32,
    pub payload_type: String,
    pub source: EventSource,
    pub actor: EventActor,
    pub subject: Option<EntityRef>,
    pub correlation_id: Option<String>,
    pub causation_id: Option<String>,
    pub trace_context: Option<String>,
    pub flow_refs: FlowRefs,
    pub payload: serde_json::Value,
}

impl EventEnvelope {
    /// Current canonical event envelope specification version.
    pub const SPEC_VERSION: &'static str = "2.0";

    /// Generates a fresh monotonic sequence number for process-local ordering.
    pub fn next_sequence() -> u64 {
        ENVELOPE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    }

    /// Generates a canonical `urn:uuid:<v4>` event identifier.
    pub fn new_id() -> Urn {
        let id_str = format!("urn:uuid:{}", Uuid::new_v4());
        Urn::from_str(&id_str).expect("valid urn:uuid format")
    }

    /// Builds an immutable v2 envelope from structured metadata and payload JSON.
    pub fn build(draft: EventEnvelopeDraft) -> Self {
        let trace_context = draft.trace_context.or_else(TraceParent::current);
        let integrity = EventIntegrity::for_payload(&draft.payload);
        let correlation_id = draft
            .correlation_id
            .or_else(|| draft.flow_refs.primary_correlation().map(ToOwned::to_owned))
            .or_else(|| draft.subject.as_ref().map(|s| s.id.clone()));

        Self {
            id: Self::new_id(),
            spec_version: Self::SPEC_VERSION.to_string(),
            timestamp: Utc::now(),
            sequence: Some(Self::next_sequence()),
            topic: draft.topic,
            event_type: draft.event_type,
            severity: draft.severity,
            outcome: draft.outcome,
            delivery_class: draft.delivery_class,
            schema_version: draft.schema_version,
            payload_type: draft.payload_type,
            source: draft.source,
            actor: draft.actor,
            subject: draft.subject,
            correlation: EventCorrelation {
                correlation_id,
                causation_id: draft.causation_id,
                trace_context,
                flow_refs: draft.flow_refs,
            },
            integrity,
            visibility_owner: draft.visibility_owner,
            payload: draft.payload,
        }
    }

    /// Convenience constructor for ad-hoc raw JSON envelopes (HTTP API and tests).
    pub fn new(
        visibility_owner: Owner,
        topic: Topic,
        crate_name: impl Into<String>,
        schema_version: u32,
        correlation_id: Option<String>,
        payload: serde_json::Value,
    ) -> Self {
        let crate_name = crate_name.into();
        let topic_name = topic.as_str().to_string();
        Self::build(EventEnvelopeDraft {
            visibility_owner,
            topic,
            event_type: EventCategory::AuditLifecycle,
            severity: EventSeverity::Info,
            outcome: Some(EventOutcome::Success),
            delivery_class: DeliveryClass::AuditDurable,
            schema_version,
            payload_type: format!("{crate_name}.{topic_name}.v{schema_version}"),
            source: EventSource::for_crate(crate_name),
            actor: EventActor::system(),
            subject: None,
            correlation_id,
            causation_id: None,
            trace_context: None,
            flow_refs: FlowRefs::default(),
            payload,
        })
    }

    /// Enriches unset origin node fields from the active process identity snapshot.
    pub fn apply_node_identity(&mut self, snap: &NodeIdentitySnapshot) {
        self.source.apply_snapshot(snap);
    }

    /// Attaches cryptographic attestation metadata to the envelope integrity block.
    pub fn with_attestation(mut self, attestation: EventAttestation) -> Self {
        self.integrity.attestation = Some(attestation);
        self
    }
}
