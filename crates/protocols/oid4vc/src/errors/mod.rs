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

//! OpenID4VCI rejections, answered with the code and body the spec gives, and a wallet's refusal
//! in OpenID4VP, with its code.

mod authorization;
mod credential;
mod token;

pub use authorization::{AuthorizationError, AuthorizationErrorCode, AuthorizationErrors};
pub use credential::{CredentialError, CredentialErrorCode, CredentialErrors};
pub use token::{TokenError, TokenErrorCode, TokenErrors};
