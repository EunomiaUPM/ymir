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

//! Reading a [`Response`]: success check, JSON and text bodies, as petition errors.

use async_trait::async_trait;
use reqwest::Response;
use serde::de::DeserializeOwned;

use ymir_core::errors::{Errors, Outcome, PetitionFailure};

use crate::refusal_text;

/// Reading a [`Response`] as a result: status check and body.
#[async_trait]
pub trait ResponseExt: Sized {
    /// Passes 2xx responses through; any other status becomes a petition error carrying the body.
    async fn ensure_success(self) -> Outcome<Self>;
    /// Deserializes the body as JSON into `T`.
    async fn parse_json<T: DeserializeOwned>(self) -> Outcome<T>;
    /// Reads the body as text.
    async fn parse_text(self) -> Outcome<String>;
    /// Why the service refused the request ([`refusal_text`] of its body), if it says.
    async fn refusal(self) -> Option<String>;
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
            PetitionFailure::HttpStatus(status),
            message,
        )
        .with_http_code(status))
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
                PetitionFailure::BodyDeserialization,
                format!("Error deserializing body: {preview}"),
            )
            .with_http_code(status)
            .with_source(e)
        })
    }

    async fn parse_text(self) -> Outcome<String> {
        let url = self.url().to_string();
        let status = self.status();
        self.text().await.map_err(|e| {
            Errors::petition(
                &url,
                "unknown",
                PetitionFailure::BodyRead,
                "Failed to read body",
            )
            .with_http_code(status)
            .with_source(e)
        })
    }

    async fn refusal(self) -> Option<String> {
        refusal_text(&self.text().await.unwrap_or_default())
    }
}
