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

use http::StatusCode;

use super::{
    BadFormat, ErrorBase, ErrorInfo, ErrorReason, Errors, HttpContext, MissingAction,
    PetitionFailure,
};

impl Errors {
    /// A call to `url` failed; [`PetitionFailure`] says how, and sets the code.
    pub fn petition(
        url: impl Into<String>,
        method: impl Into<String>,
        failure: PetitionFailure,
        reason: impl Into<String>,
    ) -> Self {
        let (status_code, error_code) = match &failure {
            PetitionFailure::Network => (StatusCode::BAD_GATEWAY, 1100),
            PetitionFailure::HttpStatus(_) => (StatusCode::BAD_GATEWAY, 1200),
            PetitionFailure::BodyRead => (StatusCode::BAD_GATEWAY, 1300),
            PetitionFailure::BodyDeserialization => (StatusCode::BAD_GATEWAY, 1400),
            PetitionFailure::Serialization => (StatusCode::INTERNAL_SERVER_ERROR, 1500),
            PetitionFailure::Concurrency => (StatusCode::SERVICE_UNAVAILABLE, 1700),
            PetitionFailure::CircuitOpen => (StatusCode::SERVICE_UNAVAILABLE, 1800),
        };
        Errors::PetitionError {
            base: ErrorBase::new("Petition Error", error_code, status_code, reason),
            ctx: HttpContext::new(None, url, method),
            failure,
        }
    }

    /// A step has to happen first; [`MissingAction`] says which, and sets the code.
    pub fn missing_action(action: MissingAction, reason: impl Into<String>) -> Self {
        let error_code = match action {
            MissingAction::Token => 3110,
            MissingAction::Wallet => 3120,
            MissingAction::Did => 3130,
            MissingAction::Onboarding => 3140,
            MissingAction::Key => 3150,
            MissingAction::Credentials => 3160,
            MissingAction::Unknown => 3100,
        };
        Errors::MissingActionError {
            base: ErrorBase::new(
                "Missing Action Error",
                error_code,
                StatusCode::PRECONDITION_FAILED,
                reason,
            ),
            action,
        }
    }

    /// The resource `id` was not found.
    pub fn missing_resource(id: impl Into<String>, reason: impl Into<String>) -> Self {
        Errors::MissingResourceError {
            base: ErrorBase::new(
                "Missing Resource Error",
                3200,
                StatusCode::NOT_FOUND,
                reason,
            ),
            resource_id: id.into(),
        }
    }

    /// Wrong format in what was sent or received; [`BadFormat`] says which, and sets the code.
    pub fn format(option: BadFormat, reason: impl Into<String>) -> Self {
        let (error_code, status_code) = match option {
            BadFormat::Sent => (4110, StatusCode::BAD_GATEWAY),
            BadFormat::Received => (4120, StatusCode::BAD_REQUEST),
            BadFormat::Unknown => (4100, StatusCode::BAD_REQUEST),
        };
        Errors::FormatError {
            base: ErrorBase::new("Format Error", error_code, status_code, reason),
        }
    }

    /// The caller is not authenticated.
    pub fn unauthorized(reason: impl Into<String>) -> Self {
        Errors::UnauthorizedError {
            base: ErrorBase::new("Unauthorized Error", 4200, StatusCode::UNAUTHORIZED, reason),
        }
    }

    /// The caller is not allowed.
    pub fn forbidden(reason: impl Into<String>) -> Self {
        Errors::ForbiddenError {
            base: ErrorBase::new("Forbidden Error", 4300, StatusCode::FORBIDDEN, reason),
        }
    }

    /// A signature, token or hash does not check out.
    pub fn security(reason: impl Into<String>) -> Self {
        Errors::SecurityError {
            base: ErrorBase::new(
                "Security Error",
                4400,
                StatusCode::UNPROCESSABLE_ENTITY,
                reason,
            ),
        }
    }

    /// A database failed.
    pub fn db(reason: impl Into<String>) -> Self {
        Errors::DatabaseError {
            base: ErrorBase::new(
                "Database Error",
                5100,
                StatusCode::INTERNAL_SERVER_ERROR,
                reason,
            ),
        }
    }

    /// The feature is not implemented.
    pub fn not_impl(reason: impl Into<String>) -> Self {
        Errors::FeatureNotImplError {
            base: ErrorBase::new(
                "Feature Not Implemented",
                5200,
                StatusCode::NOT_IMPLEMENTED,
                reason,
            ),
        }
    }

    /// The file `path` could not be read.
    pub fn read(path: impl Into<String>, reason: impl Into<String>) -> Self {
        Errors::ReadError {
            base: ErrorBase::new(
                "Read Error",
                5510,
                StatusCode::INTERNAL_SERVER_ERROR,
                reason,
            ),
            path: path.into(),
        }
    }

    /// The file `path` could not be written.
    pub fn write(path: impl Into<String>, reason: impl Into<String>) -> Self {
        Errors::WriteError {
            base: ErrorBase::new(
                "Write Error",
                5520,
                StatusCode::INTERNAL_SERVER_ERROR,
                reason,
            ),
            path: path.into(),
        }
    }

    /// A value could not be parsed.
    pub fn parse(reason: impl Into<String>) -> Self {
        Errors::ParseError {
            base: ErrorBase::new(
                "Parse Error",
                5530,
                StatusCode::INTERNAL_SERVER_ERROR,
                reason,
            ),
        }
    }

    /// A connector template is not valid; the reason also goes in `details`.
    pub fn validation(reason: impl Into<String>) -> Self {
        let reason = reason.into();
        let mut base = ErrorBase::new(
            "Error validating connector template",
            4500,
            StatusCode::BAD_REQUEST,
            reason.clone(),
        );
        base.info.details = Some(reason);
        Errors::ParseError { base }
    }

    /// Validation failure carrying every failed check, so the client sees all of them at once.
    pub fn validation_with(reasons: Vec<ErrorReason>) -> Self {
        let reason = reasons
            .iter()
            .map(|r| format!("{}: {}", r.path, r.message))
            .collect::<Vec<_>>()
            .join("; ");
        let mut base = ErrorBase::new(
            "Validation failed",
            4500,
            StatusCode::BAD_REQUEST,
            reason.clone(),
        );
        base.info.details = Some(reason);
        base.info.reasons = reasons;
        Errors::ParseError { base }
    }

    /// Unexpected error, for the cases no other variant covers.
    pub fn crazy(reason: impl Into<String>) -> Self {
        Errors::CrazyError {
            base: ErrorBase::new(
                "Something unexpected happened",
                6000,
                StatusCode::INTERNAL_SERVER_ERROR,
                reason,
            ),
        }
    }

    /// A third party failed: `who` (its host) answered `status` (5xx) saying `said`. Status 502
    /// and code 1600, so whoever gets it up the chain passes it on as it is; `source` is the
    /// original error.
    pub fn third_party_failed(who: &str, status: StatusCode, said: &str, source: Errors) -> Self {
        let reason = format!("{who} failed ({}): {said}", status.as_u16());
        Errors::RelayedError {
            base: third_party_base(reason),
        }
        .with_source(source)
    }

    /// A third party's failure that came already named (code 1600), passed on as it came.
    pub fn third_party_relayed(info: ErrorInfo, source: Errors) -> Self {
        let mut base =
            third_party_base(info.details.clone().unwrap_or_else(|| info.message.clone()));
        base.info.details = info.details;
        base.info.reasons = info.reasons;
        Errors::RelayedError { base }.with_source(source)
    }
}

impl ErrorInfo {
    /// Whether it is a third party's failure (code 1600), already named by whoever passed it on.
    pub fn is_third_party_failure(&self) -> bool {
        self.error_code == 1600
    }
}

fn third_party_base(reason: String) -> ErrorBase {
    ErrorBase::new("Third Party Error", 1600, StatusCode::BAD_GATEWAY, reason)
}
