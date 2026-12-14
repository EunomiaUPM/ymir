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

//! OpenID4VCI 1.0 messages: what the issuer publishes, the credential offer, the token and nonce,
//! and the credential request and response.

pub mod metadata;

mod build_ctx;
mod credential;
mod did_possession;
mod offer;
mod token;
mod validated_credential_request;

pub use build_ctx::BuildCtx;
pub use credential::{
    CredentialProofs, CredentialRequest, CredentialResponse, IssuedCredentialItem, VcBody,
};
pub use did_possession::DidPossession;
pub use offer::{
    AuthorizationCodeGrant, CredentialOffer, CredentialOfferGrants, CredentialOfferPassing,
    PreAuthorizedCodeGrant, TxCodeConfig, TxCodeInputMode,
};
pub use token::{NonceResponse, TokenRequest, TokenResponse};
pub use validated_credential_request::ValidatedCredentialRequest;
