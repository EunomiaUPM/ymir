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

//! What an issuer publishes: its Credential Issuer Metadata, with the configuration of each
//! credential it issues, and its Authorization Server Metadata.

mod auth_server;
mod credential_config;
mod issuer;

pub use auth_server::{
    AuthServerMetadata, CodeChallengeMethod, OidcGrantType, ResponseType, SubjectType,
    TokenEndpointAuthMethod,
};
pub use credential_config::{
    ClaimDisplay, ClaimMetadata, ClaimPathSegment, CredentialConfiguration, CredentialDefinition,
    CredentialDisplay, CredentialMetadata, CryptoBindingMethod, DisplayImage, DisplayLogo,
    FormatSpecific, KeyAttestationsRequired, ProofType, ProofTypeMetadata,
};
pub use issuer::{
    BatchCredentialIssuance, CredentialRequestEncryption, CredentialResponseEncryption,
    IssuerDisplay, IssuerMetadata,
};
