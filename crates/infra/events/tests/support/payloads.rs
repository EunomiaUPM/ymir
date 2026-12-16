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

//! Sample payloads for the tests: copies of payloads that live in the crates that emit them.

#![allow(dead_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ymir_events::{
    DeliveryClass, EntityRef, EventCategory, EventOutcome, EventPayloadTrait, EventSeverity,
    FlowRefs, ResourceAction, Topic,
};

/// Direction of a GNAP identity grant relative to the emitting participant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantDirection {
    Received,
    Requested,
}

/// Lifecycle transition of a GNAP identity grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantAction {
    Created,
    Approved,
    Finalized,
    Rejected,
    Revoked,
    Updated,
}

impl GrantAction {
    /// Emitted event topic for this grant lifecycle action.
    pub fn topic(&self) -> &'static str {
        match self {
            Self::Created => "grants:created",
            Self::Approved => "grants:approved",
            Self::Finalized => "grants:finalized",
            Self::Rejected => "grants:rejected",
            Self::Revoked => "grants:revoked",
            Self::Updated => "grants:updated",
        }
    }
}

/// Redacted GNAP grant lifecycle payload shared by Heimdall and consumer/provider `auth`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityGrantPayload {
    pub action: GrantAction,
    pub grant_id: String,
    pub direction: GrantDirection,
    pub kind: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer_participant_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer_participant_nick: Option<String>,
    #[serde(default)]
    pub vc_types: Vec<String>,
    /// Short SHA-256 fingerprint (`sha256:xxxxxxxxxxxx`) when an access token is issued; never raw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl IdentityGrantPayload {
    /// Computes a short non-reversible SHA-256 prefix for correlation without leaking tokens.
    pub fn fingerprint_token(token: &str) -> String {
        let digest = Sha256::digest(token.as_bytes());
        let prefix: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
        format!("sha256:{prefix}")
    }
}

impl EventPayloadTrait for IdentityGrantPayload {
    const TOPIC: &'static str = "grants:updated";
    const PAYLOAD_TYPE: &'static str = "identity.grant.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "identity";

    fn topic(&self) -> Topic {
        Topic::new(self.action.topic()).expect("valid static grant topic")
    }

    fn severity(&self) -> EventSeverity {
        match self.action {
            GrantAction::Rejected | GrantAction::Revoked => EventSeverity::Warn,
            _ => EventSeverity::Info,
        }
    }

    fn outcome(&self) -> Option<EventOutcome> {
        Some(match self.action {
            GrantAction::Rejected => EventOutcome::Denied,
            GrantAction::Created => EventOutcome::Pending,
            _ => EventOutcome::Success,
        })
    }

    fn subject(&self) -> Option<EntityRef> {
        Some(EntityRef::new("grant", &self.grant_id))
    }

    fn flow_refs(&self) -> FlowRefs {
        FlowRefs {
            grant_id: Some(self.grant_id.clone()),
            peer_id: self.peer_participant_id.clone(),
            ..FlowRefs::default()
        }
    }

    fn correlation_id(&self) -> Option<String> {
        Some(self.grant_id.clone())
    }
}

/// Direction of an OID4VP / DID presentation verification flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationDirection {
    Incoming,
    Outgoing,
}

/// Lifecycle transition of a verifiable presentation verification challenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationAction {
    Requested,
    Verified,
    Failed,
    Updated,
}

impl VerificationAction {
    /// Emitted event topic for this verification step.
    pub fn topic(&self) -> &'static str {
        match self {
            Self::Requested => "verifications:requested",
            Self::Verified => "verifications:verified",
            Self::Failed => "verifications:failed",
            Self::Updated => "verifications:updated",
        }
    }
}

/// Verifiable presentation attestation lifecycle payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationPayload {
    pub action: VerificationAction,
    pub grant_id: String,
    pub verification_id: String,
    pub direction: VerificationDirection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_did: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verifier_did: Option<String>,
    #[serde(default)]
    pub vc_types: Vec<String>,
    #[serde(default)]
    pub presented_vc_ids: Vec<String>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<String>,
}

impl EventPayloadTrait for VerificationPayload {
    const TOPIC: &'static str = "verifications:updated";
    const PAYLOAD_TYPE: &'static str = "identity.verification.v1";
    const CATEGORY: EventCategory = EventCategory::Attestation;
    const CRATE_NAME: &'static str = "identity";

    fn topic(&self) -> Topic {
        Topic::new(self.action.topic()).expect("valid static verification topic")
    }

    fn severity(&self) -> EventSeverity {
        match self.action {
            VerificationAction::Failed => EventSeverity::Warn,
            _ => EventSeverity::Info,
        }
    }

    fn outcome(&self) -> Option<EventOutcome> {
        Some(match self.action {
            VerificationAction::Failed => EventOutcome::Failed,
            VerificationAction::Requested => EventOutcome::Pending,
            VerificationAction::Verified | VerificationAction::Updated => EventOutcome::Success,
        })
    }

    fn subject(&self) -> Option<EntityRef> {
        Some(EntityRef::new("verification", &self.verification_id).with_parent(&self.grant_id))
    }

    fn flow_refs(&self) -> FlowRefs {
        let peer_id = match self.direction {
            VerificationDirection::Incoming => self.holder_did.clone(),
            VerificationDirection::Outgoing => self.verifier_did.clone(),
        };
        FlowRefs {
            grant_id: Some(self.grant_id.clone()),
            peer_id,
            ..FlowRefs::default()
        }
    }

    fn correlation_id(&self) -> Option<String> {
        Some(self.grant_id.clone())
    }
}

/// Keystore security audit event — enforces zero secret material in emitted payloads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeystoreAuditPayload {
    pub action: ResourceAction,
    /// `secret` or `parameter`.
    pub entry_kind: String,
    pub entry_id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_type: Option<String>,
    pub value_redacted: bool,
}

impl EventPayloadTrait for KeystoreAuditPayload {
    const TOPIC: &'static str = "keystore:updated";
    const PAYLOAD_TYPE: &'static str = "security.keystore_audit.v1";
    const CATEGORY: EventCategory = EventCategory::Security;
    const CRATE_NAME: &'static str = "keystore";

    fn topic(&self) -> Topic {
        Topic::new(format!(
            "keystore_{}s:{}",
            self.entry_kind,
            self.action.as_str()
        ))
        .unwrap_or_else(|_| Topic::new(Self::TOPIC).expect("valid static keystore topic"))
    }

    fn severity(&self) -> EventSeverity {
        match self.action {
            ResourceAction::Deleted => EventSeverity::Warn,
            _ => EventSeverity::Info,
        }
    }

    fn subject(&self) -> Option<EntityRef> {
        Some(EntityRef::new(&self.entry_kind, &self.entry_id))
    }

    fn correlation_id(&self) -> Option<String> {
        Some(self.entry_id.clone())
    }
}

/// High-frequency dataplane data access / proxy / relay telemetry record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataAccessPayload {
    pub allowed: bool,
    pub transfer_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreement_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataset_id: Option<String>,
    /// Channel (`http_proxy` or `kafka_relay`).
    pub channel: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_code: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_transferred: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub denial_reason: Option<String>,
}

impl EventPayloadTrait for DataAccessPayload {
    const TOPIC: &'static str = "dataplane:data:accessed";
    const PAYLOAD_TYPE: &'static str = "dataplane.data_access.v1";
    const CATEGORY: EventCategory = EventCategory::DataAccess;
    const CRATE_NAME: &'static str = "dataplane";

    fn topic(&self) -> Topic {
        let name = if self.allowed {
            "dataplane:data:accessed"
        } else {
            "dataplane:data:rejected"
        };
        Topic::new(name).expect("valid static data access topic")
    }

    fn delivery_class(&self) -> DeliveryClass {
        DeliveryClass::TelemetryStream
    }

    fn severity(&self) -> EventSeverity {
        if self.allowed {
            EventSeverity::Info
        } else {
            EventSeverity::Warn
        }
    }

    fn outcome(&self) -> Option<EventOutcome> {
        Some(if self.allowed {
            EventOutcome::Success
        } else {
            EventOutcome::Denied
        })
    }

    fn subject(&self) -> Option<EntityRef> {
        let mut reference = EntityRef::new("transfer_process", &self.transfer_id);
        if let Some(agreement_id) = &self.agreement_id {
            reference = reference.with_parent(agreement_id);
        }
        Some(reference)
    }

    fn flow_refs(&self) -> FlowRefs {
        FlowRefs {
            agreement_id: self.agreement_id.clone(),
            transfer_id: Some(self.transfer_id.clone()),
            dataset_id: self.dataset_id.clone(),
            peer_id: self.peer_id.clone(),
            ..FlowRefs::default()
        }
    }

    fn correlation_id(&self) -> Option<String> {
        Some(self.transfer_id.clone())
    }
}
