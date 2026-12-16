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
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};

/// The JSON body of an error answer.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ErrorInfo {
    /// Short message of the kind of error.
    pub message: String,
    /// Numeric code of the error.
    pub error_code: u16,
    /// HTTP status of the answer; not serialized.
    #[serde(skip)]
    pub status_code: StatusCode,
    /// More detail for the client, when there is any.
    pub details: Option<String>,
    /// One entry per failed check, so a client can tell which field failed and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<ErrorReason>,
}

/// A single failed check: where in the payload, a stable code and a readable message.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct ErrorReason {
    pub path: String,
    pub code: u32,
    pub message: String,
}

/// The request that failed: URL, method and the status it answered.
#[derive(Debug, Clone)]
pub struct HttpContext {
    /// Status the remote server answered, if it answered.
    pub http_code: Option<StatusCode>,
    /// URL of the request.
    pub url: String,
    /// HTTP method of the request (`GET`, `POST`…).
    pub method: String,
}

impl HttpContext {
    /// Context of a request to `url` with `method`, and the status it answered if it did.
    pub fn new(
        http_code: Option<StatusCode>,
        url: impl Into<String>,
        method: impl Into<String>,
    ) -> Self {
        Self {
            http_code,
            url: url.into(),
            method: method.into(),
        }
    }
}

/// How an outbound HTTP request failed.
#[derive(Debug)]
pub enum PetitionFailure {
    /// The host could not be reached or the connection broke.
    Network,
    /// The remote answered with a non-2xx status.
    HttpStatus(StatusCode),
    /// The response body could not be deserialized.
    BodyDeserialization,
    /// The response body could not be read.
    BodyRead,
    /// The request body could not be serialized.
    Serialization,
    /// Too many calls in flight to the host.
    Concurrency,
    /// The target host's circuit breaker is open; the call was not attempted.
    CircuitOpen,
}

impl Display for PetitionFailure {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PetitionFailure::Network => write!(f, "Network failure"),
            PetitionFailure::HttpStatus(code) => write!(f, "Remote HTTP error {}", code),
            PetitionFailure::BodyDeserialization => write!(f, "Deserialization failed"),
            PetitionFailure::BodyRead => write!(f, "Failed to read response body"),
            PetitionFailure::Serialization => write!(f, "Serialization failed"),
            PetitionFailure::Concurrency => write!(f, "Concurrency limit reached"),
            PetitionFailure::CircuitOpen => write!(f, "Circuit open"),
        }
    }
}

/// The step that has to happen first.
#[derive(Serialize, Deserialize, Debug)]
pub enum MissingAction {
    /// A token to talk to the other party.
    Token,
    /// The wallet in the session.
    Wallet,
    /// A DID in the wallet.
    Did,
    /// A key.
    Key,
    /// The onboarding in the Data Space.
    Onboarding,
    /// Verifiable credentials.
    Credentials,
    /// Not classified.
    Unknown,
}

impl Display for MissingAction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            MissingAction::Token => "Token",
            MissingAction::Wallet => "Wallet",
            MissingAction::Key => "Key",
            MissingAction::Did => "DID",
            MissingAction::Onboarding => "Onboarding",
            MissingAction::Credentials => "Credentials",
            _ => "Unknown",
        };
        write!(f, "{}", s)
    }
}

/// Which side sent the badly formatted payload.
pub enum BadFormat {
    /// What we sent.
    Sent,
    /// What we received.
    Received,
    /// Not known.
    Unknown,
}
