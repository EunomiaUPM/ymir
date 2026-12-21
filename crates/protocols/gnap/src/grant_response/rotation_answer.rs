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

use super::{ErrorCode, GrantResponse, GrantResponseKind};
use crate::access_token::AccessToken;

/// The AS's answer to a token rotation (RFC 9635 §6.1).
#[derive(Debug, Clone)]
pub enum RotationAnswer {
    /// The new token.
    Rotated(Box<AccessToken>),
    /// `invalid_rotation`: the token cannot be rotated; the client asks for a new grant.
    Refused,
}

impl GrantResponse {
    /// The answer to a token rotation; any other refusal or answer is an error.
    pub fn rotation_answer(&self) -> Outcome<RotationAnswer> {
        match self {
            GrantResponse::Approved(approved) => match &approved.kind {
                GrantResponseKind::AccessToken { access_token } => {
                    Ok(RotationAnswer::Rotated(Box::new(access_token.clone())))
                }
                GrantResponseKind::CredentialResponse { .. } => Err(Errors::format(
                    BadFormat::Received,
                    "The AS sent a credential offer when rotating a token",
                )),
            },
            GrantResponse::Error(error) => match error.error.code() {
                ErrorCode::InvalidRotation => Ok(RotationAnswer::Refused),
                _ => Err(error.refusal()),
            },
            GrantResponse::Pending(_) | GrantResponse::Processing(_) => Err(Errors::format(
                BadFormat::Received,
                "The AS answered a token rotation with an unexpected response",
            )),
        }
    }
}
