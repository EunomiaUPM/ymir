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
use ymir_crypto::Verified;
use ymir_crypto::jwt::Jwt;
use ymir_oid4vc::entities::received_verification::{Model, Plan};
use ymir_vc::types::VcRequirement;
use ymir_vc::vps::VpPayload;

/// The presentation verifier: requests to the holder's wallet and checks of what it presents.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait VerifierTrait: Send + Sync + 'static {
    /// The verification plan of a grant, asking for `vcs` (plus `gx:LegalPerson` with `gaiax`, when
    /// a registration number or label needs it); fails if nothing is asked for.
    fn build_vp_plan(&self, grant_id: &str, vcs: &[VcRequirement]) -> Outcome<Plan>;

    /// The `openid4vp://` URI for the holder's wallet, with the request by value or by reference.
    async fn generate_verification_uri(&self, verification_model: &Model) -> Outcome<String>;

    /// The signed Request Object a `request_uri` points to, echoing the wallet's `wallet_nonce`.
    async fn request_object(
        &self,
        verification_model: &Model,
        wallet_nonce: Option<String>,
    ) -> Outcome<String>;

    /// Verifies every presentation of the `vp_token` and its credentials, and marks the
    /// verification as verified or failed; returns the first presentation.
    async fn verify_all(
        &self,
        verification_model: &mut Model,
        vp_token: &str,
    ) -> Outcome<Verified<Jwt<VpPayload>>>;
}
