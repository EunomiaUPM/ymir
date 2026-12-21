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

use ymir_core::errors::{BadFormat, Errors, Outcome};

use super::{ErrorValue, GrantResponse, GrantResponseKind};

/// What a client that asked for a credential (GNAP4DS) does next with the authority's answer.
#[derive(Debug, Clone)]
pub enum CredentialAnswer {
    /// Approved: the OID4VCI credential offer at this URI.
    Offer(String),
    /// Pending until the client presents (OID4VP) the request at this URI.
    Presentation(String),
    /// Still processing: ask again later.
    Wait,
    /// The AS refused the grant, with its error.
    Refused(ErrorValue),
}

impl GrantResponse {
    /// The answer to a credential request; a token or a pending answer without `oid4vp` are
    /// errors.
    pub fn credential_answer(&self) -> Outcome<CredentialAnswer> {
        match self {
            GrantResponse::Approved(approved) => match &approved.kind {
                GrantResponseKind::CredentialResponse {
                    credential_response,
                } => Ok(CredentialAnswer::Offer(
                    credential_response.credential_uri.clone(),
                )),
                GrantResponseKind::AccessToken { .. } => Err(Errors::format(
                    BadFormat::Received,
                    "The AS sent a token where a credential offer was expected",
                )),
            },
            GrantResponse::Pending(pending) => {
                Ok(CredentialAnswer::Presentation(pending.oid4vp()?))
            }
            GrantResponse::Processing(_) => Ok(CredentialAnswer::Wait),
            GrantResponse::Error(error) => Ok(CredentialAnswer::Refused(error.error.clone())),
        }
    }
}
