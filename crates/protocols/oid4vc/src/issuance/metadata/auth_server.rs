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
use ymir_core::impl_str_enum;
use ymir_crypto::keys::Alg;

/// OAuth 2.0 Authorization Server Metadata (RFC 8414), as OpenID4VCI 1.0 §12.3 uses it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthServerMetadata {
    pub issuer: String,
    pub token_endpoint: String,
    /// Required when the `authorization_code` grant is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jwks_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes_supported: Option<Vec<String>>,
    /// Required when `authorization_endpoint` is present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_types_supported: Option<Vec<ResponseType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_modes_supported: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grant_types_supported: Option<Vec<OidcGrantType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_methods_supported: Option<Vec<TokenEndpointAuthMethod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_signing_alg_values_supported: Option<Vec<Alg>>,
    /// PKCE (RFC 7636).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_challenge_methods_supported: Option<Vec<CodeChallengeMethod>>,
    /// OpenID Connect Discovery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_types_supported: Option<Vec<SubjectType>>,
    /// OpenID Connect Discovery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_token_signing_alg_values_supported: Option<Vec<Alg>>,
    /// Pushed Authorization Requests (RFC 9126).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pushed_authorization_request_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_pushed_authorization_requests: Option<bool>,
    /// DPoP (RFC 9449).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dpop_signing_alg_values_supported: Option<Vec<Alg>>,
    /// RFC 7009.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revocation_endpoint: Option<String>,
    /// RFC 7662.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introspection_endpoint: Option<String>,
    /// Whether the Pre-Authorized Code grant may be used without `client_id`.
    #[serde(
        rename = "pre-authorized_grant_anonymous_access_supported",
        skip_serializing_if = "Option::is_none"
    )]
    pub pre_authorized_grant_anonymous_access_supported: Option<bool>,
}

impl AuthServerMetadata {
    /// Metadata for the Pre-Authorized Code flow alone, where the wallet does not authenticate;
    /// `token_endpoint` is a full URL.
    pub fn new(issuer: &str, token_endpoint: &str) -> Self {
        Self {
            issuer: issuer.to_string(),
            token_endpoint: token_endpoint.to_string(),
            grant_types_supported: Some(vec![OidcGrantType::PreAuthorizedCode]),
            token_endpoint_auth_methods_supported: Some(vec![TokenEndpointAuthMethod::None]),
            authorization_endpoint: None,
            jwks_uri: None,
            registration_endpoint: None,
            scopes_supported: None,
            response_types_supported: None,
            response_modes_supported: None,
            token_endpoint_auth_signing_alg_values_supported: None,
            code_challenge_methods_supported: None,
            subject_types_supported: None,
            id_token_signing_alg_values_supported: None,
            pushed_authorization_request_endpoint: None,
            require_pushed_authorization_requests: None,
            dpop_signing_alg_values_supported: None,
            revocation_endpoint: None,
            introspection_endpoint: None,
            pre_authorized_grant_anonymous_access_supported: None,
        }
    }
}

/// OAuth 2.0 grant types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OidcGrantType {
    AuthorizationCode,
    PreAuthorizedCode,
    RefreshToken,
    ClientCredentials,
    Other(String),
}

impl_str_enum!(OidcGrantType {
    AuthorizationCode => "authorization_code",
    PreAuthorizedCode => "urn:ietf:params:oauth:grant-type:pre-authorized_code",
    RefreshToken => "refresh_token",
    ClientCredentials => "client_credentials",
});

/// OAuth 2.0 and OpenID response types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResponseType {
    Code,
    Token,
    IdToken,
    VpToken,
    Other(String),
}

impl_str_enum!(ResponseType {
    Code => "code",
    Token => "token",
    IdToken => "id_token",
    VpToken => "vp_token",
});

/// PKCE `code_challenge_method` (RFC 7636).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CodeChallengeMethod {
    Plain,
    S256,
    Other(String),
}

impl_str_enum!(CodeChallengeMethod {
    Plain => "plain",
    S256 => "S256",
});

/// Client authentication at the Token Endpoint (RFC 6749 §2.3, OpenID Connect Discovery).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenEndpointAuthMethod {
    ClientSecretBasic,
    ClientSecretPost,
    ClientSecretJwt,
    PrivateKeyJwt,
    None,
    Other(String),
}

impl_str_enum!(TokenEndpointAuthMethod {
    ClientSecretBasic => "client_secret_basic",
    ClientSecretPost => "client_secret_post",
    ClientSecretJwt => "client_secret_jwt",
    PrivateKeyJwt => "private_key_jwt",
    None => "none",
});

/// Subject identifier types (OpenID Connect Core §8).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SubjectType {
    Public,
    Pairwise,
    Other(String),
}

impl_str_enum!(SubjectType {
    Public => "public",
    Pairwise => "pairwise",
});
