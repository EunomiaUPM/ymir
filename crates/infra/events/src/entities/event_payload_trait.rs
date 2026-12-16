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

//! The payload trait each crate implements for its own event types.

use serde::Serialize;
use ymir_core::errors::{Errors, Outcome};

use crate::entities::{
    DeliveryClass, EntityRef, EventCategory, EventContext, EventEnvelope, EventEnvelopeDraft,
    EventOutcome, EventSeverity, EventSource, FlowRefs, Topic,
};

/// Use-case-specific event payload embedded cleanly inside a canonical [`EventEnvelope`].
pub trait EventPayloadTrait: Serialize + Send + Sync + 'static {
    /// Default topic when a payload covers one action (override [`EventPayloadTrait::topic`] otherwise).
    const TOPIC: &'static str;
    /// Stable versioned payload schema identifier (e.g. `identity.grant.v1`).
    const PAYLOAD_TYPE: &'static str;
    /// High-level dataspace taxonomy.
    const CATEGORY: EventCategory;
    /// Emitting library or service crate name.
    const CRATE_NAME: &'static str;
    /// Monotonic payload schema revision.
    const SCHEMA_VERSION: u32 = 1;

    /// Concrete event topic for this payload instance.
    fn topic(&self) -> Topic {
        Topic::new(Self::TOPIC).expect("valid static event topic")
    }

    /// Persistence durability class (`AuditDurable` by default).
    fn delivery_class(&self) -> DeliveryClass {
        DeliveryClass::AuditDurable
    }

    /// Severity of the reported action.
    fn severity(&self) -> EventSeverity {
        EventSeverity::Info
    }

    /// Execution outcome of the reported action.
    fn outcome(&self) -> Option<EventOutcome> {
        Some(EventOutcome::Success)
    }

    /// Primary entity subject referenced by this event.
    fn subject(&self) -> Option<EntityRef> {
        None
    }

    /// Cross-flow correlation references derivable directly from the payload.
    fn flow_refs(&self) -> FlowRefs {
        FlowRefs::default()
    }

    /// Preferred flow correlation identifier (defaults to `flow_refs` or `subject`).
    fn correlation_id(&self) -> Option<String> {
        None
    }

    /// Materializes this payload and emission context into a canonical [`EventEnvelope`].
    fn into_envelope(&self, ctx: &EventContext, source: EventSource) -> Outcome<EventEnvelope> {
        let payload =
            serde_json::to_value(self).map_err(|e| Errors::parse(e.to_string()))?;
        let mut flow_refs = ctx.flow_refs.clone();
        flow_refs.merge_missing(&self.flow_refs());
        let correlation_id = ctx
            .correlation_id
            .clone()
            .or_else(|| self.correlation_id())
            .or_else(|| flow_refs.primary_correlation().map(ToOwned::to_owned));

        let mut envelope = EventEnvelope::build(EventEnvelopeDraft {
            visibility_owner: ctx.visibility_owner.clone(),
            topic: self.topic(),
            event_type: Self::CATEGORY,
            severity: self.severity(),
            outcome: self.outcome(),
            delivery_class: self.delivery_class(),
            schema_version: Self::SCHEMA_VERSION,
            payload_type: Self::PAYLOAD_TYPE.to_string(),
            source,
            actor: ctx.actor.clone(),
            subject: self.subject(),
            correlation_id,
            causation_id: ctx.causation_id.clone(),
            trace_context: ctx.trace_context.clone(),
            flow_refs,
            payload,
        });
        if let Some(attestation) = &ctx.attestation {
            envelope = envelope.with_attestation(attestation.clone());
        }
        Ok(envelope)
    }
}
