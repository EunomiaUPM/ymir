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

//! What a client needs around a request: base URIs, JSON headers and reading the response.

use async_trait::async_trait;
use http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use http::{HeaderMap, HeaderValue};
use reqwest::Response;
use serde::de::DeserializeOwned;

use crate::errors::{Errors, Outcome, PetitionFailure};

// ===== STRING & URI MANIPULATION =================================================================

/// Trims a fully qualified URI path layout back to its structural protocol base domain level.
pub fn trim_4_base(input: &str) -> String {
    let slashes: Vec<usize> = input.match_indices('/').map(|(i, _)| i).collect();

    if slashes.len() < 3 {
        return input.to_string();
    }

    let cut_index = slashes[2];

    input[..cut_index].to_string()
}

// ===== HTTP HEADER BUILDERS ======================================================================

/// Allocates an optimized standard HTTP [`HeaderMap`] initialized with standard application/json headers.
pub fn json_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
    headers
}

/// [`json_headers`] plus `Authorization: Bearer <token>`, sent per request instead of stored.
pub fn bearer_headers(token: &str) -> Outcome<HeaderMap> {
    let mut headers = json_headers();
    let value = HeaderValue::from_str(&format!("Bearer {token}")).map_err(|e| {
        Errors::parse(
            "Bearer token is not a valid header value",
            Some(Box::new(e)),
        )
    })?;
    headers.insert(AUTHORIZATION, value);
    Ok(headers)
}

// ===== ASYNC NETWORK RESPONSE EXTENSIONS =========================================================

/// Extended asynchronous trait provisioning high-level deserialization shortcuts over network raw [`Response`] objects.
#[async_trait]
pub trait ResponseExt: Sized {
    /// Passes 2xx responses through; any other status becomes a petition error carrying the body.
    async fn ensure_success(self) -> Outcome<Self>;
    /// Deserializes the target network wire packet payload safely into structural model representations `T`.
    async fn parse_json<T: DeserializeOwned>(self) -> Outcome<T>;
    /// Consumes the wire packet context completely, yielding a raw text payload representation.
    async fn parse_text(self) -> Outcome<String>;
}

/// Longest slice of an unparseable body echoed back in the error.
const RAW_BODY_PREVIEW: usize = 512;

#[async_trait]
impl ResponseExt for Response {
    async fn ensure_success(self) -> Outcome<Self> {
        let status = self.status();
        if status.is_success() {
            return Ok(self);
        }
        let url = self.url().to_string();
        let message = self.text().await.unwrap_or_default();
        Err(Errors::petition(
            &url,
            "unknown",
            Some(status),
            PetitionFailure::HttpStatus(status),
            message,
            None,
        ))
    }

    async fn parse_json<T: DeserializeOwned>(self) -> Outcome<T> {
        let url = self.url().to_string();
        let status = self.status();
        let raw = self.parse_text().await?;
        serde_json::from_str(&raw).map_err(|e| {
            let preview: String = raw.chars().take(RAW_BODY_PREVIEW).collect();
            Errors::petition(
                &url,
                "unknown",
                Some(status),
                PetitionFailure::BodyDeserialization,
                format!("Error deserializing body: {preview}"),
                Some(Box::new(e)),
            )
        })
    }

    async fn parse_text(self) -> Outcome<String> {
        let url = self.url().to_string();
        let status = self.status();
        self.text().await.map_err(|e| {
            Errors::petition(
                &url,
                "unknown",
                Some(status),
                PetitionFailure::BodyRead,
                "Failed to read body",
                Some(Box::new(e)),
            )
        })
    }
}
