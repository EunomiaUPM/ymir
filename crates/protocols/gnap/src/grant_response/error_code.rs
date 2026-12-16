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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

use ymir_core::errors::ErrorClass;
use ymir_core::impl_str_enum;

/// RFC 9635 §3.6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorCode {
    InvalidRequest,
    InvalidClient,
    InvalidInteraction,
    InvalidFlag,
    InvalidRotation,
    KeyRotationNotSupported,
    InvalidContinuation,
    UserDenied,
    RequestDenied,
    UnknownUser,
    UnknownInteraction,
    TooFast,
    TooManyAttempts,
    /// Ours, not in the RFC registry: the RFC has no code for our own failures.
    ServerError,
    /// Ours, not in the RFC registry: a service we called failed.
    UpstreamError,
    Other(String),
}

impl_str_enum!(ErrorCode, ignore_case {
    InvalidRequest => "invalid_request",
    InvalidClient => "invalid_client",
    InvalidInteraction => "invalid_interaction",
    InvalidFlag => "invalid_flag",
    InvalidRotation => "invalid_rotation",
    KeyRotationNotSupported => "key_rotation_not_supported",
    InvalidContinuation => "invalid_continuation",
    UserDenied => "user_denied",
    RequestDenied => "request_denied",
    UnknownUser => "unknown_user",
    UnknownInteraction => "unknown_interaction",
    TooFast => "too_fast",
    TooManyAttempts => "too_many_attempts",
    ServerError => "server_error",
    UpstreamError => "upstream_error",
});

impl ErrorCode {
    /// Class of the failure, from which the HTTP status comes.
    pub fn class(&self) -> ErrorClass {
        match self {
            Self::InvalidClient | Self::InvalidContinuation => ErrorClass::Unauthorized,
            Self::UserDenied
            | Self::RequestDenied
            | Self::UnknownUser
            | Self::UnknownInteraction
            | Self::KeyRotationNotSupported => ErrorClass::Forbidden,
            Self::ServerError => ErrorClass::Internal,
            Self::UpstreamError => ErrorClass::Upstream,
            // TODO: too_fast and too_many_attempts are a 429, which no class gives yet.
            _ => ErrorClass::Invalid,
        }
    }
}

impl From<ErrorClass> for ErrorCode {
    fn from(class: ErrorClass) -> Self {
        match class {
            ErrorClass::Invalid
            | ErrorClass::NotFound
            | ErrorClass::Conflict
            | ErrorClass::NotImplemented => Self::InvalidRequest,
            ErrorClass::Unauthorized | ErrorClass::Rejected => Self::InvalidClient,
            ErrorClass::Forbidden | ErrorClass::Precondition => Self::RequestDenied,
            ErrorClass::Upstream | ErrorClass::Unavailable => Self::UpstreamError,
            ErrorClass::Internal => Self::ServerError,
        }
    }
}
