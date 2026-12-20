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

//! OpenID4VP 1.0 messages: the Authorization Request, by value or by reference with its signed
//! Request Object, the DCQL query, what the wallet posts back (`vp_token` included) and the state of a verification.

mod authorization_request;
mod client_metadata;
mod dcql;
mod direct_post;
mod presentations_by_query;
mod presented_vcs;
mod request_object;
mod request_passing;
mod resolved_request;
mod status;

pub use authorization_request::{
    AuthorizationRequest, DECENTRALIZED_IDENTIFIER_PREFIX, DIRECT_POST, REDIRECT_URI_PREFIX,
    RequestReference, UNTRUSTED_REQUEST,
};
pub use client_metadata::client_metadata;
pub use dcql::{CredentialQuery, CredentialQueryMeta, CredentialSetQuery, DcqlQuery};
pub use direct_post::{DirectPostPayload, DirectPostResponse};
pub use presentations_by_query::{PresentationsByQuery, QueryAnswer};
pub use presented_vcs::PresentedVcs;
pub use request_object::{
    REQUEST_OBJECT_MEDIA_TYPE, RequestObjectPayload, RequestUriPost, SELF_ISSUED_AUDIENCE,
};
pub use request_passing::RequestPassing;
pub use resolved_request::{ResolvedRequest, VerifierProof};
pub use status::VerificationStatus;
