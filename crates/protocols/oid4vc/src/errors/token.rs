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

use std::fmt::{Display, Formatter};

use serde_json::json;
use ymir_core::errors::{DomainError, ErrorClass, Errors};

/// Error codes of the Token Endpoint (RFC 6749 §5.2, as OpenID4VCI 1.0 §6.3 uses them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenErrorCode {
    InvalidRequest,
    InvalidClient,
    InvalidGrant,
    UnauthorizedClient,
    UnsupportedGrantType,
    InvalidScope,
}

impl TokenErrorCode {
    /// The code as it goes on the wire.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::InvalidClient => "invalid_client",
            Self::InvalidGrant => "invalid_grant",
            Self::UnauthorizedClient => "unauthorized_client",
            Self::UnsupportedGrantType => "unsupported_grant_type",
            Self::InvalidScope => "invalid_scope",
        }
    }
}

/// A rejected token request, answered with 400 and `{error, error_description}`.
#[derive(Debug)]
pub struct TokenError {
    pub code: TokenErrorCode,
    pub reason: String,
}

impl Display for TokenError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl std::error::Error for TokenError {}

impl DomainError for TokenError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Invalid
    }
    fn code(&self) -> u16 {
        4610
    }
    fn message(&self) -> &'static str {
        "Token Request Error"
    }
    fn body(&self) -> Option<serde_json::Value> {
        Some(json!({ "error": self.code.as_str(), "error_description": self.reason }))
    }
}

/// `Errors::token_request(...)`, available with this trait in scope.
pub trait TokenErrors {
    /// A [`TokenError`] with its code and reason.
    fn token_request(code: TokenErrorCode, reason: impl Into<String>) -> Errors;
}

impl TokenErrors for Errors {
    fn token_request(code: TokenErrorCode, reason: impl Into<String>) -> Errors {
        Errors::domain(TokenError {
            code,
            reason: reason.into(),
        })
    }
}
