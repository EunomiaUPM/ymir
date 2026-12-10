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

use ymir_core::errors::{BadFormat, Errors, Outcome};

// ===== AXUM EXTRACTOR LAYER UNWRAPPERS ===========================================================

/// Safely unwraps inbound Axum extract json vectors, converting framework errors into internal [`Errors::FormatError`].
pub fn extract_payload<T>(payload: Result<Json<T>, JsonRejection>) -> Outcome<T> {
    payload.map(|Json(v)| v).map_err(|e| {
        Errors::format(
            BadFormat::Received,
            "Error extracting Json payload",
        ).with_source(e)
    })
}

/// Safely unwraps inbound Axum extract form parameters, converting errors into internal framework errors.
pub fn extract_form_payload<T>(payload: Result<Form<T>, FormRejection>) -> Outcome<T> {
    payload.map(|Form(v)| v).map_err(|e| {
        Errors::format(
            BadFormat::Received,
            "Error extracting form payload",
        ).with_source(e)
    })
}

/// Dispatches localized key parsing queries over standard unstructured query hash matrixes.
pub fn extract_query_param(params: &HashMap<String, String>, key: &str) -> Outcome<String> {
    params.get(key).cloned().ok_or_else(|| {
        Errors::format(
            BadFormat::Received,
            format!("Unable to retrieve '{}' from query params", key),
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
        .ok_or_else(|| Errors::unauthorized("GNAP token missing"))
}

/// Validates perimeter headers to parse standard OAuth2 style Bearer authorization strings.
pub fn extract_bearer_token(headers: &HeaderMap) -> Outcome<String> {
    headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|token| token.to_string())
        .ok_or_else(|| Errors::unauthorized("Bearer token missing"))
}

/// Parses unstructured network payload parameters safely into strongly typed data space [`Urn`] footprints.
pub fn extract_path_urn(urn: &String) -> Outcome<Urn> {
    let id_urn =
        Urn::from_str(urn).map_err(|e| Errors::parse(format!("Invalid Urn: {}", e)))?;
    Ok(id_urn)
}
