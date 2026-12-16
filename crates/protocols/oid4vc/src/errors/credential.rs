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

/// Error codes of the Credential Endpoint (OpenID4VCI 1.0 §8.3.1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialErrorCode {
    InvalidCredentialRequest,
    UnknownCredentialConfiguration,
    UnknownCredentialIdentifier,
    InvalidProof,
    InvalidNonce,
    InvalidEncryptionParameters,
    CredentialRequestDenied,
}

impl CredentialErrorCode {
    /// The code as it goes on the wire.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidCredentialRequest => "invalid_credential_request",
            Self::UnknownCredentialConfiguration => "unknown_credential_configuration",
            Self::UnknownCredentialIdentifier => "unknown_credential_identifier",
            Self::InvalidProof => "invalid_proof",
            Self::InvalidNonce => "invalid_nonce",
            Self::InvalidEncryptionParameters => "invalid_encryption_parameters",
            Self::CredentialRequestDenied => "credential_request_denied",
        }
    }
}

/// A rejected credential request, answered with 400 and `{error, error_description}`.
#[derive(Debug)]
pub struct CredentialError {
    pub code: CredentialErrorCode,
    pub reason: String,
}

impl Display for CredentialError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl std::error::Error for CredentialError {}

impl DomainError for CredentialError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Invalid
    }
    fn code(&self) -> u16 {
        4600
    }
    fn message(&self) -> &'static str {
        "Credential Request Error"
    }
    fn body(&self) -> Option<serde_json::Value> {
        Some(json!({ "error": self.code.as_str(), "error_description": self.reason }))
    }
}

/// `Errors::credential_request(...)`, available with this trait in scope.
pub trait CredentialErrors {
    /// A [`CredentialError`] with its code and reason.
    fn credential_request(code: CredentialErrorCode, reason: impl Into<String>) -> Errors;
}

impl CredentialErrors for Errors {
    fn credential_request(code: CredentialErrorCode, reason: impl Into<String>) -> Errors {
        Errors::domain(CredentialError {
            code,
            reason: reason.into(),
        })
    }
}
