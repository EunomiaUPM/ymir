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
use crate::access_token::AccessToken;

/// What a client that asked for an access token (GNAP4DS) does next with the AS's answer.
#[derive(Debug, Clone)]
pub enum TokenAnswer {
    /// Approved: the token, with what it grants.
    Granted(Box<AccessToken>),
    /// Pending until the client presents (OID4VP) the request at this URI.
    Presentation(String),
    /// Still processing: ask again later.
    Wait,
    /// The AS refused the grant, with its error.
    Refused(ErrorValue),
}

impl GrantResponse {
    /// The answer to an access-token request; a credential offer or a pending answer without
    /// `oid4vp` are errors.
    pub fn token_answer(&self) -> Outcome<TokenAnswer> {
        match self {
            GrantResponse::Approved(approved) => match &approved.kind {
                GrantResponseKind::AccessToken { access_token } => {
                    Ok(TokenAnswer::Granted(Box::new(access_token.clone())))
                }
                GrantResponseKind::CredentialResponse { .. } => Err(Errors::format(
                    BadFormat::Received,
                    "The AS sent a credential offer where a token was expected",
                )),
            },
            GrantResponse::Pending(pending) => Ok(TokenAnswer::Presentation(pending.oid4vp()?)),
            GrantResponse::Processing(_) => Ok(TokenAnswer::Wait),
            GrantResponse::Error(error) => Ok(TokenAnswer::Refused(error.error.clone())),
        }
    }
}
