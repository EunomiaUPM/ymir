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

//! The payload digest and the optional attestation of an event.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Cryptographic signature metadata reserved for verifiable event attestation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventAttestation {
    pub format: String,
    pub signer_did: String,
    pub signature: String,
}

impl EventAttestation {
    /// Derives non-reversible SHA-256 attestation metadata from verified or issued credential bytes.
    pub fn from_material_digest(
        format: impl Into<String>,
        signer_did: impl Into<String>,
        signed_material: &str,
    ) -> Self {
        let hash = Sha256::digest(signed_material.as_bytes());
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        Self {
            format: format.into(),
            signer_did: signer_did.into(),
            signature: format!("sha256:{hex}"),
        }
    }
}

/// Integrity digest over the canonicalized payload JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventIntegrity {
    pub payload_digest: String,
    pub canonicalization: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attestation: Option<EventAttestation>,
}

impl EventIntegrity {
    /// RFC 8785 canonicalization tag stored alongside SHA-256 digests.
    pub const RFC8785_SHA256: &'static str = "rfc8785-sha256";

    /// Computes a deterministic RFC 8785 SHA-256 digest over `payload`.
    pub fn for_payload(payload: &serde_json::Value) -> Self {
        let canonical = json_canon::to_string(payload).unwrap_or_else(|_| payload.to_string());
        let hash = Sha256::digest(canonical.as_bytes());
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        Self {
            payload_digest: format!("sha256:{hex}"),
            canonicalization: Self::RFC8785_SHA256.to_string(),
            attestation: None,
        }
    }

    /// Returns true if `payload` matches `self.payload_digest` under RFC 8785 canonicalization.
    pub fn verify_payload(&self, payload: &serde_json::Value) -> bool {
        Self::for_payload(payload).payload_digest == self.payload_digest
    }
}
