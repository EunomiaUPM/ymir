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

use async_trait::async_trait;
use ymir_core::errors::Outcome;
use ymir_core::types::access::RolePath;
use ymir_crypto::jwt::{Jwt, JwtClaims};
use ymir_data::entities::shared::issuance;
use ymir_oid4vc::issuance::metadata::{AuthServerMetadata, IssuerMetadata};
use ymir_oid4vc::issuance::{
    BuildCtx, CredentialOffer, CredentialOfferPassing, CredentialRequest, TokenResponse,
    ValidatedCredentialRequest,
};
use ymir_vc::types::{VcType, VcTypeConfig};
use ymir_vc::vcs::VcPayload;

/// The credential issuer: offers, metadata, token, nonce, request checks and signing.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait IssuerTrait: Send + Sync + 'static {
    // ===== OFFER =================================================================================

    /// The issuance plan with the `requested` configurations this issuer can issue; fails if none
    /// is left. `role` may see and handle the issuance.
    async fn build_issuance_plan(
        &self,
        role: &RolePath,
        id: &str,
        build_ctx: BuildCtx,
        requested: Vec<VcTypeConfig>,
        available_vcs: &[VcType],
    ) -> Outcome<issuance::Plan>;

    /// The pre-authorized credential offer of an issuance.
    fn get_cred_offer_data(&self, model: &issuance::Model) -> CredentialOffer;

    /// The `openid-credential-offer://` URI, with the offer by value or by reference.
    fn generate_issuing_uri(&self, offer_type: CredentialOfferPassing) -> Outcome<String>;

    // ===== METADATA ==============================================================================

    /// The `.well-known/openid-credential-issuer` metadata.
    fn get_issuer_metadata(&self, vcs: &[VcType]) -> IssuerMetadata;

    /// The metadata of the authorization server behind the issuer.
    fn get_oauth_server_data(&self) -> AuthServerMetadata;

    // ===== ISSUANCE ==============================================================================

    /// The token response for an issuance's pre-authorized code.
    fn get_token(&self, model: &issuance::Model) -> TokenResponse;

    /// A fresh `c_nonce` for the Nonce Endpoint (OpenID4VCI 1.0 §7): five minutes, one use.
    fn new_nonce(&self) -> String;

    /// Checks the request's token and proof of possession.
    async fn validate_cred_req(
        &self,
        issuance: &issuance::Model,
        cred_req: CredentialRequest,
        token: &str,
    ) -> Outcome<ValidatedCredentialRequest>;

    /// Signs the credential's claims with the issuer's identity key.
    async fn sign_claims(&self, claims: &JwtClaims<VcPayload>) -> Outcome<Jwt<VcPayload>>;
}
