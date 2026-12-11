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

#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};
use ymir_vc::types::VcTypeConfig;

/// Credential Request (OpenID4VCI 1.0 §8.2): by configuration id or by identifier, never both.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_configuration_id: Option<VcTypeConfig>,
    /// Only when the token response gave `credential_identifiers`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_identifier: Option<String>,
    /// Required when the configuration has `proof_types_supported`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proofs: Option<CredentialProofs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_response_encryption: Option<serde_json::Value>,
}

/// The proofs of possession, under the key of their one proof type.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CredentialProofs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jwt: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ldp_vp: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attestation: Option<Vec<String>>,
}

/// Credential Response (OpenID4VCI 1.0 §8.3): the credentials, or how to ask for them later.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credentials: Option<Vec<IssuedCredentialItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// Seconds to wait before asking again for a deferred credential.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_id: Option<String>,
}

impl CredentialResponse {
    /// The credentials, issued now.
    pub fn synchronous(credentials: Vec<VcBody>) -> Self {
        Self {
            credentials: Some(
                credentials
                    .into_iter()
                    .map(|credential| IssuedCredentialItem { credential })
                    .collect(),
            ),
            transaction_id: None,
            interval: None,
            notification_id: None,
        }
    }

    /// No credentials yet: the wallet asks again with `transaction_id` after `interval` seconds.
    pub fn deferred(transaction_id: impl Into<String>, interval: u64) -> Self {
        Self {
            credentials: None,
            transaction_id: Some(transaction_id.into()),
            interval: Some(interval),
            notification_id: None,
        }
    }
}

/// One entry of `credentials`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssuedCredentialItem {
    pub credential: VcBody,
}

/// An issued credential: a bare string for JWT formats, a JSON object for `ldp_vc`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
#[serde(untagged)]
pub enum VcBody {
    Jwt(String),
    JsonLd(serde_json::Value),
}

impl VcBody {
    pub fn jwt(signed: impl Into<String>) -> Self {
        Self::Jwt(signed.into())
    }
}
