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

//! Which node and crate emitted an event.

use serde::{Deserialize, Serialize};
use ymir_config::types::NodeIdentitySnapshot;

/// Origin node metadata stamped onto every canonical envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventSource {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataspace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub participant_id: Option<String>,
    pub service: String,
    pub instance_id: String,
    pub crate_name: String,
}

impl EventSource {
    /// Builds a placeholder source carrying only the emitting crate before pipeline normalization.
    pub fn for_crate(crate_name: impl Into<String>) -> Self {
        Self {
            dataspace_id: None,
            participant_id: None,
            service: "unknown".to_string(),
            instance_id: "unknown".to_string(),
            crate_name: crate_name.into(),
        }
    }

    /// Builds a fully populated source from a node identity snapshot.
    pub fn from_snapshot(snap: &NodeIdentitySnapshot, crate_name: impl Into<String>) -> Self {
        Self {
            dataspace_id: snap.dataspace_id.clone(),
            participant_id: snap.participant_id.clone(),
            service: snap.service.clone(),
            instance_id: snap.instance_id.clone(),
            crate_name: crate_name.into(),
        }
    }

    /// Fills unset node fields from `snap` without overwriting explicit origins.
    pub fn apply_snapshot(&mut self, snap: &NodeIdentitySnapshot) {
        if self.dataspace_id.is_none() {
            self.dataspace_id = snap.dataspace_id.clone();
        }
        if self.participant_id.is_none() {
            self.participant_id = snap.participant_id.clone();
        }
        if self.service.trim().is_empty() || self.service == "unknown" {
            self.service = snap.service.clone();
        }
        if self.instance_id.trim().is_empty() || self.instance_id == "unknown" {
            self.instance_id = snap.instance_id.clone();
        }
    }
}
