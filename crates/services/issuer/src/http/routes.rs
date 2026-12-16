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

/// Paths of the OID4VCI issuer: the agents mount their router with them, and the service builds the
/// offer URI and the metadata endpoints with them.
pub struct IssuerRoutes;

impl IssuerRoutes {
    pub const PREFIX: &'static str = "/issuer";
    /// Credential offer of an issuance, by `?id=` (`credential_offer_uri`).
    pub const CREDENTIAL_OFFER: &'static str = "/credentialOffer";
    pub const TOKEN: &'static str = "/token";
    pub const CREDENTIAL: &'static str = "/credential";
    /// Nonce Endpoint (OpenID4VCI 1.0 §7).
    pub const NONCE: &'static str = "/nonce";
    /// Issuer metadata, at the root of the host.
    pub const METADATA: &'static str = "/.well-known/openid-credential-issuer";
    /// Metadata of the issuer's authorization server, at the root of the host.
    pub const AS_METADATA: &'static str = "/.well-known/oauth-authorization-server";
}
