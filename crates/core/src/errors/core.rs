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

use std::backtrace::Backtrace;
use std::fmt::{Display, Formatter};

use http::StatusCode;

use super::{AnyError, DomainError, ErrorInfo, HttpContext, MissingAction, PetitionFailure};

/// What every error carries: the answer for the client, the reason, the cause and where it happened.
#[derive(Debug)]
pub struct ErrorBase {
    pub(crate) info: Box<ErrorInfo>,
    pub(crate) reason: String,
    pub(crate) source: Option<AnyError>,
    pub(crate) backtrace: Box<Backtrace>,
}

impl ErrorBase {
    /// A base with its message, code and status, capturing the backtrace here. Only the
    /// constructors of [`Errors`] build one, so every code comes from the table.
    pub(crate) fn new(
        message: impl Into<String>,
        error_code: u16,
        status_code: StatusCode,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            info: Box::new(ErrorInfo {
                message: message.into(),
                error_code,
                status_code,
                details: None,
                reasons: Vec::new(),
            }),
            reason: reason.into(),
            source: None,
            backtrace: Box::new(Backtrace::capture()),
        }
    }

    /// Message, code, status and details.
    pub fn info(&self) -> &ErrorInfo {
        &self.info
    }

    /// Why it happened, for the logs.
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// The error that caused it, if any.
    pub fn source(&self) -> Option<&AnyError> {
        self.source.as_ref()
    }
}

/// The error of every ymir crate. Each variant adds to its [`ErrorBase`] what is particular to it.
#[derive(Debug)]
pub enum Errors {
    /// A call to another service failed.
    PetitionError {
        base: ErrorBase,
        ctx: HttpContext,
        failure: PetitionFailure,
    },
    /// A step that has to happen first has not.
    MissingActionError {
        base: ErrorBase,
        action: MissingAction,
    },
    /// A resource was not found.
    MissingResourceError {
        base: ErrorBase,
        resource_id: String,
    },
    /// A file could not be read.
    ReadError {
        base: ErrorBase,
        path: String,
    },
    /// A file could not be written.
    WriteError {
        base: ErrorBase,
        path: String,
    },
    /// Something sent or received has the wrong format.
    FormatError { base: ErrorBase },
    /// The caller is not authenticated.
    UnauthorizedError { base: ErrorBase },
    /// The caller is authenticated but not allowed.
    ForbiddenError { base: ErrorBase },
    /// A signature, token or hash does not check out.
    SecurityError { base: ErrorBase },
    /// A database failed, whatever its engine; the driver's error goes in `source`.
    DatabaseError { base: ErrorBase },
    /// The feature is not implemented.
    FeatureNotImplError { base: ErrorBase },
    /// A value could not be parsed or validated.
    ParseError { base: ErrorBase },
    /// Unexpected error, for the cases no other variant covers.
    CrazyError { base: ErrorBase },
    /// A third party behind the call failed (it answered 5xx): code 1600, 502, and who it was in
    /// the reason (see [`Errors::third_party_failed`]).
    RelayedError { base: ErrorBase },
    /// Error of another crate, carried as a [`DomainError`].
    Domain {
        base: ErrorBase,
        error: Box<dyn DomainError>,
    },
}

impl Errors {
    /// What every variant carries.
    pub fn base(&self) -> &ErrorBase {
        match self {
            Errors::PetitionError { base, .. }
            | Errors::MissingActionError { base, .. }
            | Errors::MissingResourceError { base, .. }
            | Errors::ReadError { base, .. }
            | Errors::WriteError { base, .. }
            | Errors::FormatError { base, .. }
            | Errors::UnauthorizedError { base, .. }
            | Errors::ForbiddenError { base, .. }
            | Errors::SecurityError { base, .. }
            | Errors::DatabaseError { base, .. }
            | Errors::FeatureNotImplError { base, .. }
            | Errors::ParseError { base, .. }
            | Errors::CrazyError { base, .. }
            | Errors::RelayedError { base }
            | Errors::Domain { base, .. } => base,
        }
    }

    pub(super) fn base_mut(&mut self) -> &mut ErrorBase {
        match self {
            Errors::PetitionError { base, .. }
            | Errors::MissingActionError { base, .. }
            | Errors::MissingResourceError { base, .. }
            | Errors::ReadError { base, .. }
            | Errors::WriteError { base, .. }
            | Errors::FormatError { base, .. }
            | Errors::UnauthorizedError { base, .. }
            | Errors::ForbiddenError { base, .. }
            | Errors::SecurityError { base, .. }
            | Errors::DatabaseError { base, .. }
            | Errors::FeatureNotImplError { base, .. }
            | Errors::ParseError { base, .. }
            | Errors::CrazyError { base, .. }
            | Errors::RelayedError { base }
            | Errors::Domain { base, .. } => base,
        }
    }
}

impl Display for Errors {
    /// The message; with `{:#}`, the message and its reason.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let base = self.base();
        if f.alternate() {
            write!(f, "{}: {}", base.info.message, base.reason)
        } else {
            write!(f, "{}", base.info.message)
        }
    }
}

impl std::error::Error for Errors {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.base()
            .source
            .as_deref()
            .map(|source| source as &(dyn std::error::Error + 'static))
    }
}
