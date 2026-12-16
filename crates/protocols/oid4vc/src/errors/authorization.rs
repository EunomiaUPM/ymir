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

use ymir_core::errors::{DomainError, ErrorClass, Errors};
use ymir_core::impl_str_enum;

/// Error codes of an Authorization Error Response (OpenID4VP 1.0 §8.5): why a wallet does not
/// present. The wallet sends them to the verifier's response URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationErrorCode {
    // RFC 6749, as §8.5 narrows them
    InvalidScope,
    InvalidRequest,
    InvalidClient,
    /// The holder refused, or has no matching credentials.
    AccessDenied,
    // OpenID4VP 1.0
    VpFormatsNotSupported,
    InvalidRequestUriMethod,
    InvalidTransactionData,
    WalletUnavailable,
    /// Any other code, as it came.
    Other(String),
}

impl_str_enum!(AuthorizationErrorCode {
    InvalidScope => "invalid_scope",
    InvalidRequest => "invalid_request",
    InvalidClient => "invalid_client",
    AccessDenied => "access_denied",
    VpFormatsNotSupported => "vp_formats_not_supported",
    InvalidRequestUriMethod => "invalid_request_uri_method",
    InvalidTransactionData => "invalid_transaction_data",
    WalletUnavailable => "wallet_unavailable",
});

/// A wallet's refusal to present (OpenID4VP 1.0 §8.5), with its code.
#[derive(Debug)]
pub struct AuthorizationError {
    pub code: AuthorizationErrorCode,
    pub description: Option<String>,
}

impl Display for AuthorizationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.description {
            Some(description) => write!(
                f,
                "wallet refused to present ({}): {description}",
                self.code
            ),
            None => write!(f, "wallet refused to present ({})", self.code),
        }
    }
}

impl std::error::Error for AuthorizationError {}

impl DomainError for AuthorizationError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Forbidden
    }
    fn code(&self) -> u16 {
        4620
    }
    fn message(&self) -> &'static str {
        "Wallet Refusal"
    }
}

/// `Errors::wallet_refusal(...)`, available with this trait in scope.
pub trait AuthorizationErrors {
    /// An [`AuthorizationError`] with the wallet's code and description.
    fn wallet_refusal(code: AuthorizationErrorCode, description: Option<String>) -> Errors;
}

impl AuthorizationErrors for Errors {
    fn wallet_refusal(code: AuthorizationErrorCode, description: Option<String>) -> Errors {
        Errors::domain(AuthorizationError { code, description })
    }
}
