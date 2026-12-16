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
use ymir_vc::types::VcTypeConfig;

/// Credential Offer (OpenID4VCI 1.0 §4.1.1).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialOffer {
    pub credential_issuer: String,
    /// Keys of `credential_configurations_supported` in the issuer's metadata.
    pub credential_configuration_ids: Vec<VcTypeConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grants: Option<CredentialOfferGrants>,
}

impl CredentialOffer {
    /// An offer for the Pre-Authorized Code flow.
    pub fn pre_authorized(
        issuer: impl Into<String>,
        pre_authorized_code: impl Into<String>,
        configurations: &[VcTypeConfig],
    ) -> Self {
        Self {
            credential_issuer: issuer.into(),
            credential_configuration_ids: configurations.to_vec(),
            grants: Some(CredentialOfferGrants {
                authorization_code: None,
                pre_authorized_code: Some(PreAuthorizedCodeGrant {
                    pre_authorized_code: pre_authorized_code.into(),
                    tx_code: None,
                    authorization_server: None,
                }),
            }),
        }
    }
}

/// The grants the wallet may use to get a token.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CredentialOfferGrants {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_code: Option<AuthorizationCodeGrant>,
    #[serde(
        rename = "urn:ietf:params:oauth:grant-type:pre-authorized_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub pre_authorized_code: Option<PreAuthorizedCodeGrant>,
}

/// Authorization Code grant of an offer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationCodeGrant {
    /// Binds the later Authorization Request to this offer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_server: Option<String>,
}

/// Pre-Authorized Code grant of an offer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreAuthorizedCodeGrant {
    #[serde(rename = "pre-authorized_code")]
    pub pre_authorized_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_code: Option<TxCodeConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_server: Option<String>,
}

/// What the wallet must ask the holder for as Transaction Code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxCodeConfig {
    /// `numeric` when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_mode: Option<TxCodeInputMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    /// At most 300 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TxCodeInputMode {
    Numeric,
    Text,
}

/// How the issuer hands the offer over: `credential_offer_uri` (from an id) or `credential_offer`.
pub enum CredentialOfferPassing {
    ByReference(String),
    ByValue(CredentialOffer),
}
