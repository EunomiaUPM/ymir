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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use super::{VcRefreshService, VcSchema, VcStatus};
use crate::types::vcs::{VcIssuer, VcType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::utils::OneOrMany;
use std::str::FromStr;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VcDocument {
    /// URLs or embedded contexts (VC DM 2.0 §4.3).
    #[serde(rename = "@context")]
    pub context: Vec<Value>,
    pub id: String,
    // pub r#type: Vec<String>,
    /// One or more types (VC DM §4.5): a string or an array.
    pub r#type: OneOrMany<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub issuer: VcIssuer,
    #[serde(rename = "credentialSubject")]
    pub credential_subject: Value, // This is specific for each type of VC
    #[serde(rename = "validFrom", skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<DateTime<Utc>>,
    #[serde(rename = "validUntil", skip_serializing_if = "Option::is_none")]
    pub valid_until: Option<DateTime<Utc>>,
    #[serde(rename = "credentialStatus", skip_serializing_if = "Option::is_none")]
    pub credential_status: Option<OneOrMany<VcStatus>>,
    #[serde(rename = "credentialSchema", skip_serializing_if = "Option::is_none")]
    pub credential_schema: Option<Vec<VcSchema>>,
    #[serde(rename = "refreshService", skip_serializing_if = "Option::is_none")]
    pub refresh_service: Option<VcRefreshService>,
    #[serde(rename = "termsOfUse", skip_serializing_if = "Option::is_none")]
    pub terms_of_use: Option<Value>,
    /// One or more, kept as received: the Gaia-X Notary sends a single one without `type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Value>,
}

impl VcDocument {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn specialized_type(&self) -> Option<VcType> {
        let t = self
            .r#type
            .iter()
            .find(|t| t.as_str() != "VerifiableCredential")
            .map(|s| s.as_str());
        t.and_then(|t| VcType::from_str(t).ok())
    }
    pub fn holder_did(&self) -> Option<&str> {
        self.credential_subject.get("id")?.as_str()
    }
    pub fn issuer_did(&self) -> &str {
        self.issuer.id()
    }
    pub fn is_expired(&self) -> bool {
        match self.valid_until {
            Some(until) => Utc::now() > until,
            None => false,
        }
    }
    pub fn is_active(&self) -> bool {
        let now = Utc::now();
        let started = self.valid_from.map_or(true, |from| from <= now);
        let not_expired = self.valid_until.map_or(true, |until| now < until);
        started && not_expired
    }
}
