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

use crate::certs::Certificate;
use crate::dids::Kid;
use crate::keys::PublicKey;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ymir_core::errors::{BadFormat, Errors, Outcome};

/// The header member naming the signing key (RFC 7515 §4.1); serialized as that member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "KeyMembers", into = "KeyMembers")]
pub enum JwtKey {
    /// A `kid` that is a DID URL, resolved through the DID Document.
    DidKid(Kid),
    /// A `kid` that is only a name, such as a key in an OIDC issuer's JWKS (Keycloak).
    NamedKid(String),
    /// The public key itself, as a JWK.
    Jwk(Value),
    /// An X.509 certificate chain, leaf first.
    X5c(Vec<String>),
}

impl JwtKey {
    /// The `kid`, a DID URL.
    pub fn kid(&self) -> Outcome<&Kid> {
        match self {
            JwtKey::DidKid(kid) => Ok(kid),
            other => Err(other.not("kid")),
        }
    }

    /// The embedded `jwk`, as a public key; a private one is refused.
    pub fn jwk(&self) -> Outcome<PublicKey> {
        match self {
            JwtKey::Jwk(jwk) => {
                if jwk.get("d").is_some() {
                    return Err(Errors::security("JWT header carries a private key"));
                }
                PublicKey::parse_from_jwk(jwk)
            }
            other => Err(other.not("jwk")),
        }
    }

    /// The leaf certificate of `x5c`, only parsed: validating the chain is the caller's job.
    pub fn cert(&self) -> Outcome<Certificate> {
        match self {
            JwtKey::X5c(chain) => {
                let leaf = chain
                    .first()
                    .ok_or_else(|| Errors::format(BadFormat::Received, "empty x5c"))?;
                Certificate::try_from_x5c(leaf)
            }
            other => Err(other.not("x5c")),
        }
    }

    /// The header member it is written as.
    pub fn member(&self) -> &'static str {
        match self {
            JwtKey::DidKid(_) | JwtKey::NamedKid(_) => "kid",
            JwtKey::Jwk(_) => "jwk",
            JwtKey::X5c(_) => "x5c",
        }
    }

    fn not(&self, expected: &str) -> Errors {
        let got = match self {
            JwtKey::DidKid(_) => "kid (DID URL)",
            JwtKey::NamedKid(_) => "kid (not a DID URL)",
            JwtKey::Jwk(_) => "jwk",
            JwtKey::X5c(_) => "x5c",
        };
        Errors::security(format!(
            "JWT header names its key as '{got}', '{expected}' expected"
        ))
    }
}

/// The three header members that can name the key, as they are read and written.
#[derive(Serialize, Deserialize)]
struct KeyMembers {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    jwk: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    x5c: Option<Vec<String>>,
}

/// Exactly one member; a `kid` is a [`Kid`] when it parses as a DID URL. The error is text, so
/// serde keeps it in its message.
impl TryFrom<KeyMembers> for JwtKey {
    type Error = String;

    fn try_from(m: KeyMembers) -> Result<Self, Self::Error> {
        match (m.kid, m.jwk, m.x5c) {
            (Some(kid), None, None) => Ok(match Kid::parse(&kid) {
                Ok(did_url) => JwtKey::DidKid(did_url),
                Err(_) => JwtKey::NamedKid(kid),
            }),
            (None, Some(jwk), None) => Ok(JwtKey::Jwk(jwk)),
            (None, None, Some(x5c)) => Ok(JwtKey::X5c(x5c)),
            (None, None, None) => Err("JWT header names no key (kid, jwk or x5c)".to_string()),
            _ => Err("JWT header names its key more than once".to_string()),
        }
    }
}

impl From<JwtKey> for KeyMembers {
    fn from(key: JwtKey) -> Self {
        let mut m = KeyMembers {
            kid: None,
            jwk: None,
            x5c: None,
        };
        match key {
            JwtKey::DidKid(kid) => m.kid = Some(kid.to_string()),
            JwtKey::NamedKid(name) => m.kid = Some(name),
            JwtKey::Jwk(jwk) => m.jwk = Some(jwk),
            JwtKey::X5c(x5c) => m.x5c = Some(x5c),
        }
        m
    }
}
