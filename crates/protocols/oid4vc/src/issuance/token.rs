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

use serde::{Deserialize, Serialize};

use super::metadata::OidcGrantType;

/// Token Request of the Pre-Authorized Code flow (OpenID4VCI 1.0 §6.1), sent as a form.
#[derive(Debug, Deserialize, Serialize)]
pub struct TokenRequest {
    pub grant_type: OidcGrantType,
    #[serde(rename = "pre-authorized_code")]
    pub pre_authorized_code: String,
    /// Required when the offer asked for one.
    #[serde(default)]
    pub tx_code: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
}

/// Token Response (OpenID4VCI 1.0 §6.2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    /// Lifetime of `access_token`, in seconds.
    pub expires_in: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// RFC 9396, with the OpenID4VCI `credential_identifiers`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_details: Option<serde_json::Value>,
}

impl TokenResponse {
    /// A Bearer token response; `refresh_token`, `scope` and `authorization_details` stay `None`.
    pub fn new(token: impl Into<String>, expires_in: u32) -> Self {
        Self {
            access_token: token.into(),
            token_type: "Bearer".to_string(),
            expires_in,
            refresh_token: None,
            scope: None,
            authorization_details: None,
        }
    }
}

/// Nonce Response (OpenID4VCI 1.0 §7.2): the challenge for the proof of possession.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NonceResponse {
    pub c_nonce: String,
}
