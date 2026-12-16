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
use ymir_core::errors::Outcome;
use ymir_crypto::Verified;
use ymir_crypto::jwt::Jwt;

use super::{AuthorizationRequest, RequestObjectPayload, RequestReference};

/// What a wallet resolved: the request and who it checked sent it. In JSON, the request's fields
/// and `verifier` side by side.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedRequest {
    #[serde(flatten)]
    pub request: AuthorizationRequest,
    #[serde(default)]
    pub verifier: VerifierProof,
}

/// Who signed the request, as far as the wallet could check.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VerifierProof {
    SignedBy {
        did: String,
    },
    #[default]
    Unsigned,
}

impl ResolvedRequest {
    /// A verified Request Object, signed by the DID its reference names.
    pub fn signed(
        request: &Verified<Jwt<RequestObjectPayload>>,
        reference: &RequestReference,
    ) -> Outcome<Self> {
        Ok(Self {
            request: AuthorizationRequest::from_request_object(request, reference)?,
            verifier: VerifierProof::SignedBy {
                did: reference.did().to_string(),
            },
        })
    }

    /// A request by value, which nobody signs.
    pub fn by_value(uri: &str) -> Outcome<Self> {
        Ok(Self {
            request: AuthorizationRequest::parse(uri)?,
            verifier: VerifierProof::Unsigned,
        })
    }
}
