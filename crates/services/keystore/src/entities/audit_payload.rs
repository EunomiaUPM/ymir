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

//! The audit event of a keystore change, without the secret material.

use serde::{Deserialize, Serialize};
use ymir_events::{
    EntityRef, EventCategory, EventPayloadTrait, EventSeverity, ResourceAction, Topic,
};

/// Start of the topics of the parameter audits (`keystore_parameters:<action>`).
pub(crate) const PARAMETER_TOPICS: &str = "keystore_parameters:";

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
