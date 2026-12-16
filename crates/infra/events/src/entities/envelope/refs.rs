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

//! What an event is about and which flows it belongs to.

use serde::{Deserialize, Serialize};

/// Target entity reference for uniform cross-service indexing and UI routing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityRef {
    pub kind: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
}

impl EntityRef {
    /// Creates a subject reference without a parent link.
    pub fn new(kind: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            id: id.into(),
            parent_id: None,
        }
    }

    /// Attaches an optional parent identifier (such as an agreement under a transfer).
    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }
}

/// Indexed cross-flow identifiers linking identity, negotiation, agreements and data access.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowRefs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreement_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub negotiation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataset_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer_id: Option<String>,
}

impl FlowRefs {
    /// Returns true when no flow reference fields are set.
    pub fn is_empty(&self) -> bool {
        self.agreement_id.is_none()
            && self.transfer_id.is_none()
            && self.negotiation_id.is_none()
            && self.grant_id.is_none()
            && self.dataset_id.is_none()
            && self.peer_id.is_none()
    }

    /// Picks the strongest partition key candidate across flow identifiers.
    pub fn primary_correlation(&self) -> Option<&str> {
        self.transfer_id
            .as_deref()
            .or(self.agreement_id.as_deref())
            .or(self.negotiation_id.as_deref())
            .or(self.grant_id.as_deref())
            .or(self.dataset_id.as_deref())
            .or(self.peer_id.as_deref())
    }

    /// Merges non-empty references from `other` when missing in `self`.
    pub fn merge_missing(&mut self, other: &Self) {
        if self.agreement_id.is_none() {
            self.agreement_id = other.agreement_id.clone();
        }
        if self.transfer_id.is_none() {
            self.transfer_id = other.transfer_id.clone();
        }
        if self.negotiation_id.is_none() {
            self.negotiation_id = other.negotiation_id.clone();
        }
        if self.grant_id.is_none() {
            self.grant_id = other.grant_id.clone();
        }
        if self.dataset_id.is_none() {
            self.dataset_id = other.dataset_id.clone();
        }
        if self.peer_id.is_none() {
            self.peer_id = other.peer_id.clone();
        }
    }
}

/// Causal and distributed tracing metadata attached to an event.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventCorrelation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub causation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_context: Option<String>,
    #[serde(default)]
    pub flow_refs: FlowRefs,
}
