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

use std::collections::HashMap;
use std::str::FromStr;

use axum::extract::rejection::{FormRejection, JsonRejection};
use axum::http::HeaderMap;
use axum::{Form, Json};
use urn::Urn;

use ymir_core::errors::{BadFormat, ErrorClass, Errors, Outcome};
use ymir_gnap::grant_response::ErrorCode;

// ===== AXUM EXTRACTOR LAYER UNWRAPPERS ===========================================================

/// Safely unwraps inbound Axum extract json vectors, converting framework errors into internal [`Errors::FormatError`].
pub fn extract_payload<T>(payload: Result<Json<T>, JsonRejection>) -> Outcome<T> {
    payload.map(|Json(v)| v).map_err(|e| {
        Errors::format(
            BadFormat::Received,
            "Error extracting Json payload",
            Some(Box::new(e)),
        )
    })
}

/// Safely unwraps inbound Axum extract form parameters, converting errors into internal framework errors.
pub fn extract_form_payload<T>(payload: Result<Form<T>, FormRejection>) -> Outcome<T> {
    payload.map(|Form(v)| v).map_err(|e| {
        Errors::format(
            BadFormat::Received,
            "Error extracting form payload",
            Some(Box::new(e)),
        )
    })
}

/// Dispatches localized key parsing queries over standard unstructured query hash matrixes.
pub fn extract_query_param(params: &HashMap<String, String>, key: &str) -> Outcome<String> {
    params.get(key).cloned().ok_or_else(|| {
        Errors::format(
            BadFormat::Received,
            format!("Unable to retrieve '{}' from query params", key),
            None,
        )
    })
}

// ===== AUTHORIZATION TOKEN PROCESSING ============================================================

/// Validates perimeter headers to parse detached GNAP capability token values.
pub fn extract_gnap_token(headers: &HeaderMap) -> Outcome<String> {
    headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|s| s.strip_prefix("GNAP "))
        .map(|token| token.to_string())
        .ok_or_else(|| Errors::unauthorized("GNAP token missing", None))
}

/// Validates perimeter headers to parse standard OAuth2 style Bearer authorization strings.
pub fn extract_bearer_token(headers: &HeaderMap) -> Outcome<String> {
    headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|token| token.to_string())
        .ok_or_else(|| Errors::unauthorized("Bearer token missing", None))
}

/// Parses unstructured network payload parameters safely into strongly typed data space [`Urn`] footprints.
pub fn extract_path_urn(urn: &String) -> Outcome<Urn> {
    let id_urn =
        Urn::from_str(urn).map_err(|e| Errors::parse(format!("Invalid Urn: {}", e), None))?;
    Ok(id_urn)
}

// ===== TRUST FRAMEWORK SPECIFIC CONVERSIONS ======================================================

/// Translates systemic internal Rust domain errors into formalized external GNAP payload error protocols.
pub fn errors_to_error_code(e: &Errors) -> ErrorCode {
    match e {
        // Client-side: Malformed or unmappable inputs
        Errors::FormatError { .. } => ErrorCode::InvalidRequest,
        Errors::CredentialRequestError { .. } => ErrorCode::InvalidRequest,
        Errors::ParseError { .. } => ErrorCode::InvalidRequest,
        Errors::FeatureNotImplError { .. } => ErrorCode::InvalidRequest,

        // Client-side: Invalid cryptographic boundary assertions
        Errors::UnauthorizedError { .. } => ErrorCode::InvalidClient,
        Errors::SecurityError { .. } => ErrorCode::InvalidClient,

        // Client-side: Valid identities explicitly denied by policies
        Errors::ForbiddenError { .. } => ErrorCode::RequestDenied,
        Errors::MissingActionError { .. } => ErrorCode::RequestDenied,

        // Client-side: Unknown target identifiers
        Errors::MissingResourceError { .. } => ErrorCode::InvalidRequest,

        // Server-side: Opaque database or internal infrastructure failure boundaries
        Errors::DatabaseError { .. }
        | Errors::ReadError { .. }
        | Errors::WriteError { .. }
        | Errors::VaultError { .. }
        | Errors::EnvVarError { .. }
        | Errors::ModuleNotActiveError { .. }
        | Errors::CrazyError { .. } => ErrorCode::Other("server_error".to_string()),

        // Server-side: Errors encountered when executing external network data boundaries
        Errors::PetitionError { .. }
        | Errors::ProviderError { .. }
        | Errors::ConsumerError { .. }
        | Errors::AuthorityError { .. }
        | Errors::WalletError { .. } => ErrorCode::Other("upstream_error".to_string()),

        Errors::Domain { error, .. } => class_to_error_code(error.class()),
    }
}

/// GNAP error code for an [`ErrorClass`], as the variants above map it.
pub fn class_to_error_code(class: ErrorClass) -> ErrorCode {
    match class {
        ErrorClass::Invalid
        | ErrorClass::NotFound
        | ErrorClass::Conflict
        | ErrorClass::NotImplemented => ErrorCode::InvalidRequest,
        ErrorClass::Unauthorized | ErrorClass::Rejected => ErrorCode::InvalidClient,
        ErrorClass::Forbidden | ErrorClass::Precondition => ErrorCode::RequestDenied,
        ErrorClass::Upstream | ErrorClass::Unavailable => {
            ErrorCode::Other("upstream_error".to_string())
        }
        ErrorClass::Internal => ErrorCode::Other("server_error".to_string()),
    }
}
