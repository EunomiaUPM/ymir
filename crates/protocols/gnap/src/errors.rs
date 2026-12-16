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

//! GNAP rejections with their RFC 9635 code, and the code for any of our errors.

use std::fmt::{Display, Formatter};

use serde_json::json;
use ymir_core::errors::{DomainError, ErrorClass, Errors};

use crate::grant_response::ErrorCode;

/// A rejection with its GNAP code, answered as `{"error": code}`.
#[derive(Debug)]
pub struct GnapError {
    pub code: ErrorCode,
    pub reason: String,
}

impl Display for GnapError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl std::error::Error for GnapError {}

impl DomainError for GnapError {
    fn class(&self) -> ErrorClass {
        self.code.class()
    }
    fn code(&self) -> u16 {
        4800
    }
    fn message(&self) -> &'static str {
        "GNAP Error"
    }
    fn body(&self) -> Option<serde_json::Value> {
        Some(json!({ "error": self.code.to_string() }))
    }
}

/// `Errors::gnap(...)`, available with this trait in scope.
pub trait GnapErrors {
    /// A [`GnapError`] with its code and reason.
    fn gnap(code: ErrorCode, reason: impl Into<String>) -> Errors;
}

impl GnapErrors for Errors {
    fn gnap(code: ErrorCode, reason: impl Into<String>) -> Errors {
        Errors::domain(GnapError {
            code,
            reason: reason.into(),
        })
    }
}

/// A [`GnapError`] keeps its code; any other error gets one from its kind.
impl From<&Errors> for ErrorCode {
    fn from(e: &Errors) -> Self {
        match e {
            Errors::FormatError { .. }
            | Errors::FeatureNotImplError { .. }
            | Errors::MissingResourceError { .. } => Self::InvalidRequest,
            Errors::UnauthorizedError { .. } | Errors::SecurityError { .. } => Self::InvalidClient,
            Errors::ForbiddenError { .. } | Errors::MissingActionError { .. } => {
                Self::RequestDenied
            }
            Errors::ParseError { .. }
            | Errors::DatabaseError { .. }
            | Errors::ReadError { .. }
            | Errors::WriteError { .. }
            | Errors::CrazyError { .. } => Self::ServerError,
            Errors::PetitionError { .. } | Errors::RelayedError { .. } => Self::UpstreamError,
            Errors::Domain { error, .. } => match e.downcast::<GnapError>() {
                Some(gnap) => gnap.code.clone(),
                None => error.class().into(),
            },
        }
    }
}
