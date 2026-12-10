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

use serde::{Deserialize, Serialize};

use ymir_vc::types::VcTypeConfig;

// ════════════════════════════════════════════════════════════════════════════════
//   CredentialRequest
// ════════════════════════════════════════════════════════════════════════════════

/// Credential Request received at the Credential Endpoint (OIDC4VCI 1.0 §8.1).
///
/// Either `credential_configuration_id` OR `credential_identifier` MUST be
/// present (mutually exclusive). `proofs` is required when the issuer mandates
/// proof of possession (our case for `jwt_vc_json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialRequest {
    /// References a key in `credential_configurations_supported` of the Issuer
    /// Metadata. REQUIRED when no `credential_identifier` is present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_configuration_id: Option<VcTypeConfig>,

    /// Refers to a specific Credential previously authorised via
    /// `authorization_details`. REQUIRED when the AS returned identifiers in
    /// the token response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_identifier: Option<String>,

    /// Proofs of possession of the holder's key. REQUIRED when the issuer's
    /// configuration requires proofs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proofs: Option<CredReqProofs>,

    /// JWE parameters for encrypting the credential response. OPTIONAL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_response_encryption: Option<serde_json::Value>,
}

// ════════════════════════════════════════════════════════════════════════════════
//   CredReqProofs
// ════════════════════════════════════════════════════════════════════════════════

/// Batch of proofs of the same type for batch issuance.
///
/// Per spec, only one variant is populated per request, matching the chosen
/// proof_type.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CredReqProofs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jwt: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ldp_vp: Option<Vec<serde_json::Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub attestation: Option<Vec<String>>,
}
