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
use ymir_core::impl_str_enum;
use ymir_crypto::keys::Alg;
use ymir_vc::types::{VcFormat, VcType};

/// One entry of `credential_configurations_supported` (OpenID4VCI 1.0 §12.2.4).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialConfiguration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Required when the credential is bound to a key of the holder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cryptographic_binding_methods_supported: Option<Vec<CryptoBindingMethod>>,
    /// Algorithms the issuer signs this credential with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_signing_alg_values_supported: Option<Vec<Alg>>,
    /// Required when `cryptographic_binding_methods_supported` is present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_types_supported: Option<HashMap<ProofType, ProofTypeMetadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_metadata: Option<CredentialMetadata>,
    #[serde(flatten)]
    pub format_data: FormatSpecific,
}

impl CredentialConfiguration {
    pub fn format(&self) -> VcFormat {
        self.format_data.format()
    }

    /// `jwt_vc_json` for `vc_type`, bound to the holder's `did:jwk` or `did:web` by a JWT proof.
    pub fn jwt_vc_json(vc_type: &VcType) -> Self {
        let proof_types = HashMap::from([(
            ProofType::Jwt,
            ProofTypeMetadata {
                proof_signing_alg_values_supported: Alg::supported(),
                key_attestations_required: None,
            },
        )]);

        Self {
            scope: None,
            cryptographic_binding_methods_supported: Some(vec![
                CryptoBindingMethod::DidJwk,
                CryptoBindingMethod::DidWeb,
            ]),
            credential_signing_alg_values_supported: Some(Alg::supported()),
            proof_types_supported: Some(proof_types),
            credential_metadata: None,
            format_data: FormatSpecific::JwtVcJson {
                credential_definition: CredentialDefinition {
                    r#type: vec!["VerifiableCredential".to_string(), vc_type.to_string()],
                    context: None,
                },
            },
        }
    }
}

/// How a wallet shows the credential and its claims; format-specific metadata goes first.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<Vec<CredentialDisplay>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claims: Option<Vec<ClaimMetadata>>,
}

/// The `format` of a configuration and the fields it brings (Appendix A).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "format")]
pub enum FormatSpecific {
    #[serde(rename = "jwt_vc_json")]
    JwtVcJson {
        credential_definition: CredentialDefinition,
    },
    #[serde(rename = "jwt_vc_json-ld")]
    JwtVcJsonLd {
        credential_definition: CredentialDefinition,
    },
    #[serde(rename = "ldp_vc")]
    LdpVc {
        credential_definition: CredentialDefinition,
    },
    #[serde(rename = "dc+sd-jwt", alias = "vc+sd-jwt")]
    SdJwtVc { vct: String },
    #[serde(rename = "mso_mdoc")]
    MsoMdoc { doctype: String },
}

impl FormatSpecific {
    pub fn format(&self) -> VcFormat {
        match self {
            Self::JwtVcJson { .. } => VcFormat::JwtVcJson,
            Self::JwtVcJsonLd { .. } => VcFormat::JwtVcJsonLd,
            Self::LdpVc { .. } => VcFormat::LdpVc,
            Self::SdJwtVc { .. } => VcFormat::SdJwtVc,
            Self::MsoMdoc { .. } => VcFormat::MsoMdoc,
        }
    }
}

/// How the credential is bound to a key of the holder.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CryptoBindingMethod {
    Jwk,
    CoseKey,
    /// Any DID method.
    Did,
    DidJwk,
    DidKey,
    DidWeb,
    DidEbsi,
    DidIon,
    Other(String),
}

impl_str_enum!(CryptoBindingMethod {
    Jwk => "jwk",
    CoseKey => "cose_key",
    Did => "did",
    DidJwk => "did:jwk",
    DidKey => "did:key",
    DidWeb => "did:web",
    DidEbsi => "did:ebsi",
    DidIon => "did:ion",
});

/// Proof types of the Credential Request, keys of `proof_types_supported` (§8.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProofType {
    Jwt,
    LdpVp,
    DiVp,
    Attestation,
    Other(String),
}

impl_str_enum!(ProofType {
    Jwt => "jwt",
    LdpVp => "ldp_vp",
    DiVp => "di_vp",
    Attestation => "attestation",
});

/// What the issuer accepts for one proof type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProofTypeMetadata {
    pub proof_signing_alg_values_supported: Vec<Alg>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_attestations_required: Option<KeyAttestationsRequired>,
}

/// The key attestations the issuer requires; their values belong to each attestation framework.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyAttestationsRequired {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_storage: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_authentication: Option<Vec<String>>,
}

/// `credential_definition` of the W3C formats (`jwt_vc_json`, `jwt_vc_json-ld`, `ldp_vc`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialDefinition {
    #[serde(rename = "type")]
    pub r#type: Vec<String>,
    /// Required for `jwt_vc_json-ld` and `ldp_vc`; absent for `jwt_vc_json`.
    #[serde(rename = "@context", skip_serializing_if = "Option::is_none")]
    pub context: Option<Vec<String>>,
}

/// How the credential is shown in one locale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialDisplay {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<DisplayLogo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_image: Option<DisplayImage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayLogo {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayImage {
    pub uri: String,
}

/// One claim of the credential (Appendix B.2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimMetadata {
    /// Where the claim is: keys, array indices, or `None` (JSON `null`) for every element.
    pub path: Vec<Option<ClaimPathSegment>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandatory: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<Vec<ClaimDisplay>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ClaimPathSegment {
    Key(String),
    Index(u64),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
