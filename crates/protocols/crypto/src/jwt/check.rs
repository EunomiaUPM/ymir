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

use std::sync::Arc;

use async_trait::async_trait;
use ymir_core::errors::Outcome;

use crate::keys::PublicKey;

/// What a [`Jwt`](super::Jwt) is checked against: where its key may come from and, if given, the
/// audience it must name.
#[derive(Clone)]
pub struct JwtCheck {
    pub trust: KeyTrust,
    pub audience: Option<String>,
}

impl JwtCheck {
    /// The key comes from the signer's DID Document.
    pub fn did(audience: Option<String>) -> Self {
        Self {
            trust: KeyTrust::Did,
            audience,
        }
    }

    /// The key comes from an issuer's JWKS.
    pub fn jwks(source: Arc<dyn JwksSource>, audience: Option<String>) -> Self {
        Self {
            trust: KeyTrust::Jwks(source),
            audience,
        }
    }
}

/// Where the signing key may come from. The header only says how the signer names its key; the
/// caller decides which way it accepts, and any other is rejected.
#[derive(Clone)]
pub enum KeyTrust {
    /// `kid` is a DID URL: the DID is resolved and the key must be authorised for `T::PURPOSE`.
    Did,
    /// `kid` names a key of an issuer's JWKS (OIDC providers such as Keycloak).
    Jwks(Arc<dyn JwksSource>),
    // TODO: HeaderJwk,             // the key in the header's `jwk`: whoever holds it (OID4VCI proofs)
    // TODO: X5c { anchors: … },    // `x5c` chain up to a trust anchor (ymir-trust's anchors)
}

/// Gives the key an issuer names `kid` in its JWKS; implemented where the issuer is known
/// (ymir-oauth: discovery, cache and refresh).
#[async_trait]
pub trait JwksSource: Send + Sync {
    async fn key(&self, kid: &str) -> Outcome<PublicKey>;
}
