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

//! Who emits an event, for whom and within which flow.

use ymir_core::types::access::{UserTrait, Visibility};
use ymir_http::telemetry::TraceParent;
use ymir_oauth::Owner;

use crate::entities::{EventActor, EventAttestation, FlowRefs};

/// Call-site metadata describing who performed an action, visibility scope and causal trace.
#[derive(Debug, Clone)]
pub struct EventContext {
    pub visibility_owner: Owner,
    pub actor: EventActor,
    pub correlation_id: Option<String>,
    pub causation_id: Option<String>,
    pub trace_context: Option<String>,
    pub flow_refs: FlowRefs,
    pub attestation: Option<EventAttestation>,
}

impl EventContext {
    /// Context of `actor` acting on a record of `visibility_owner`, in the current trace.
    fn new(visibility_owner: Owner, actor: EventActor) -> Self {
        Self {
            visibility_owner,
            actor,
            correlation_id: None,
            causation_id: None,
            trace_context: TraceParent::current(),
            flow_refs: FlowRefs::default(),
            attestation: None,
        }
    }

    /// Context for an interactive API caller acting on their private record.
    pub fn for_user(user: &impl UserTrait) -> Self {
        Self::new(Owner::private(user), EventActor::human(user))
    }

    /// Context for a user action creating a record with explicit visibility.
    pub fn for_user_with_visibility(user: &impl UserTrait, visibility: Visibility) -> Self {
        Self::new(Owner::of(user, Some(visibility)), EventActor::human(user))
    }

    /// Context for a background or service-owned record (`SystemWorker` actor by default).
    pub fn for_owner(visibility_owner: Owner) -> Self {
        Self::new(visibility_owner, EventActor::system())
    }

    /// Context for an incoming peer protocol message targeting a local `visibility_owner`.
    pub fn for_peer(
        visibility_owner: Owner,
        peer_id: impl Into<String>,
        role: Option<String>,
    ) -> Self {
        let peer_id = peer_id.into();
        Self::new(visibility_owner, EventActor::peer(peer_id.clone(), role)).with_peer_id(peer_id)
    }

    /// Updates record visibility while preserving user and role ownership.
    pub fn with_visibility(mut self, visibility: Visibility) -> Self {
        self.visibility_owner.visibility = visibility;
        self
    }

    /// Overrides the actor responsible for the event.
    pub fn with_actor(mut self, actor: EventActor) -> Self {
        self.actor = actor;
        self
    }

    /// Attaches a flow correlation identifier (e.g. `grant_id`, agreement or transfer ID).
    pub fn with_correlation(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }

    /// Attaches the upstream causing event/message identifier.
    pub fn with_causation(mut self, causation_id: impl Into<String>) -> Self {
        self.causation_id = Some(causation_id.into());
        self
    }

    /// Attaches an explicit W3C `traceparent` string when resuming across async boundaries.
    pub fn with_trace_context(mut self, trace_context: Option<String>) -> Self {
        self.trace_context = trace_context;
        self
    }

    /// Replaces or sets cross-flow references.
    pub fn with_flow_refs(mut self, flow_refs: FlowRefs) -> Self {
        self.flow_refs = flow_refs;
        self
    }

    /// Attaches cryptographic attestation metadata to the resulting envelope.
    pub fn with_attestation(mut self, attestation: EventAttestation) -> Self {
        self.attestation = Some(attestation);
        self
    }

    /// Sets the agreement reference in `flow_refs`.
    pub fn with_agreement_id(mut self, id: impl Into<String>) -> Self {
        self.flow_refs.agreement_id = Some(id.into());
        self
    }

    /// Sets the transfer process reference in `flow_refs`.
    pub fn with_transfer_id(mut self, id: impl Into<String>) -> Self {
        self.flow_refs.transfer_id = Some(id.into());
        self
    }

    /// Sets the negotiation process reference in `flow_refs`.
    pub fn with_negotiation_id(mut self, id: impl Into<String>) -> Self {
        self.flow_refs.negotiation_id = Some(id.into());
        self
    }

    /// Sets the identity grant reference in `flow_refs`.
    pub fn with_grant_id(mut self, id: impl Into<String>) -> Self {
        self.flow_refs.grant_id = Some(id.into());
        self
    }

    /// Sets the catalog dataset reference in `flow_refs`.
    pub fn with_dataset_id(mut self, id: impl Into<String>) -> Self {
        self.flow_refs.dataset_id = Some(id.into());
        self
    }

    /// Sets the remote peer identifier in `flow_refs`.
    pub fn with_peer_id(mut self, id: impl Into<String>) -> Self {
        self.flow_refs.peer_id = Some(id.into());
        self
    }
}
