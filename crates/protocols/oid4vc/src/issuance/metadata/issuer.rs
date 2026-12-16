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

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ymir_vc::types::{VcFormat, VcType, VcTypeConfig};

use super::{CredentialConfiguration, DisplayLogo};

/// Credential Issuer Metadata (OpenID4VCI 1.0 §12.2.4), at `/.well-known/openid-credential-issuer`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssuerMetadata {
    pub credential_issuer: String,
    pub credential_endpoint: String,
    pub credential_configurations_supported: HashMap<VcTypeConfig, CredentialConfiguration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_servers: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_credential_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_request_encryption: Option<CredentialRequestEncryption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_response_encryption: Option<CredentialResponseEncryption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_credential_issuance: Option<BatchCredentialIssuance>,
    /// The same metadata as a JWT signed by the issuer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_metadata: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<Vec<IssuerDisplay>>,
}

impl IssuerMetadata {
    /// One `jwt_vc_json` configuration per type and a Nonce Endpoint; it is its own AS. The
    /// endpoints are full URLs, from the routes of whoever serves them.
    pub fn new(
        issuer: &str,
        credential_endpoint: &str,
        nonce_endpoint: &str,
        vc_types: &[VcType],
    ) -> Self {
        let mut supported = HashMap::new();
        for vc_type in vc_types {
            for format in VcFormat::supported() {
                let config = VcTypeConfig::new(vc_type.clone(), format.clone());
                let cred_config = match format {
                    VcFormat::JwtVcJson => CredentialConfiguration::jwt_vc_json(config.vc_type()),
                    _ => continue,
                };
                supported.insert(config, cred_config);
            }
        }

        Self {
            credential_issuer: issuer.to_string(),
            credential_endpoint: credential_endpoint.to_string(),
            credential_configurations_supported: supported,
            authorization_servers: Some(vec![issuer.to_string()]),
            nonce_endpoint: Some(nonce_endpoint.to_string()),
            deferred_credential_endpoint: None,
            notification_endpoint: None,
            credential_request_encryption: None,
            credential_response_encryption: None,
            batch_credential_issuance: None,
            signed_metadata: None,
            display: None,
        }
    }
}

/// How the wallet may encrypt its Credential Request (JOSE `enc` and `zip` values).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialRequestEncryption {
    /// The issuer's keys to encrypt to, as a JWK Set.
    pub jwks: Value,
    pub enc_values_supported: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip_values_supported: Option<Vec<String>>,
    pub encryption_required: bool,
}

/// How the issuer may encrypt its Credential Response (JOSE `alg`, `enc` and `zip` values).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialResponseEncryption {
    pub alg_values_supported: Vec<String>,
    pub enc_values_supported: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip_values_supported: Option<Vec<String>>,
    pub encryption_required: bool,
}

/// Batch issuance: present only when the issuer supports it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCredentialIssuance {
    /// At least 2.
    pub batch_size: u32,
}

/// The issuer's name and logo for one locale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssuerDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// BCP 47 language tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<DisplayLogo>,
}
