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

use std::sync::RwLock;

use uuid::Uuid;
use ymir_http::telemetry::Telemetry;

use super::EventsConfig;

/// Immutable snapshot of the emitting node's runtime identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeIdentitySnapshot {
    pub dataspace_id: Option<String>,
    pub service: String,
    pub instance_id: String,
    pub participant_id: Option<String>,
}

/// Thread-safe runtime identity updated once the agent resolves its own participant DID.
#[derive(Debug)]
pub struct EventNodeIdentity {
    dataspace_id: Option<String>,
    has_explicit_service: bool,
    service: RwLock<String>,
    instance_id: String,
    participant_id: RwLock<Option<String>>,
}

impl EventNodeIdentity {
    /// The identity of this process: the service name from the telemetry when `config` and the
    /// environment do not pin one.
    pub fn for_process(config: &EventsConfig) -> Self {
        let default_service = Telemetry::service_name().unwrap_or_else(|| "ymir-agent".to_string());
        Self::from_config(config, &default_service)
    }

    /// Initializes identity from `EventsConfig` with a fallback service name.
    pub fn from_config(config: &EventsConfig, default_service: &str) -> Self {
        let generated_instance = Uuid::new_v4().to_string();
        let has_explicit_service = EventsConfig::non_empty(config.service_name.as_deref())
            .is_some()
            || EventsConfig::non_empty_env(&["YMIR_SERVICE_NAME", "OTEL_SERVICE_NAME"]).is_some();
        Self {
            dataspace_id: config.resolve_dataspace_id(),
            has_explicit_service,
            service: RwLock::new(config.resolve_service_name(default_service)),
            instance_id: config.resolve_instance_id(&generated_instance),
            participant_id: RwLock::new(None),
        }
    }

    /// Sets the boot process default service name when config/env did not pin one.
    pub fn set_default_service(&self, service: &str) {
        if self.has_explicit_service {
            return;
        }
        self.set_service(service);
    }

    /// Updates the logical service name unconditionally.
    pub fn set_service(&self, service: impl Into<String>) {
        if let Some(clean) = EventsConfig::non_empty(Some(&service.into())) {
            if let Ok(mut guard) = self.service.write() {
                *guard = clean;
            }
        }
    }

    /// Updates the local participant DID/identifier after wallet or gatekeeper boot.
    pub fn set_participant_id(&self, participant_id: Option<String>) {
        let clean = EventsConfig::non_empty(participant_id.as_deref());
        if let Ok(mut guard) = self.participant_id.write() {
            *guard = clean;
        }
    }

    /// Captures a point-in-time snapshot of node identity fields for event envelopes.
    pub fn snapshot(&self) -> NodeIdentitySnapshot {
        let service = self
            .service
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_else(|_| "ymir-agent".to_string());
        let participant_id = self
            .participant_id
            .read()
            .ok()
            .and_then(|guard| guard.clone());
        NodeIdentitySnapshot {
            dataspace_id: self.dataspace_id.clone(),
            service,
            instance_id: self.instance_id.clone(),
            participant_id,
        }
    }
}
