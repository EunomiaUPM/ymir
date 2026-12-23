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

//! Which identity provider authenticates the users of an app (the `oauth` block of its config).

use serde::{Deserialize, Serialize};

use ymir_core::types::access::{USER_TOKEN_HEADER, UserInfo};

/// Who authenticates the users, chosen in the yaml with `provider`. Without the block, `static`
/// as the system user, so nothing has to be configured locally.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum OauthConfig {
    /// The agent's own OAuth server (ds-agent). Not operational yet: nothing starts with it.
    BuiltIn,
    /// Keycloak behind an authenticating proxy, which forwards the user's token.
    Keycloak(KeycloakConfig),
    /// No users: only the service token gets in, for a service that other services call.
    Service,
    /// Every request acts as this user. Local development only.
    Static(UserInfo),
}

impl Default for OauthConfig {
    fn default() -> Self {
        Self::Static(UserInfo::system())
    }
}

/// How the user's token reaches the app from the proxy in front of Keycloak.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct KeycloakConfig {
    /// Header where the proxy forwards the user's token. `Authorization` stays for the
    /// protocols (GNAP, DSP, OID4VCI).
    pub user_header: String,
    /// Verify the token (signature, expiry and issuer) instead of trusting the proxy.
    pub strict: bool,
    /// The realm that issues the tokens (its URL, as in their `iss`); required with `strict`.
    /// The signing keys are fetched from its OpenID configuration.
    pub issuer: Option<String>,
    /// With `strict`, the client the token has to be for (`aud`); any when not set.
    pub audience: Option<String>,
}

impl Default for KeycloakConfig {
    fn default() -> Self {
        Self {
            user_header: USER_TOKEN_HEADER.to_string(),
            strict: false,
            issuer: None,
            audience: None,
        }
    }
}
