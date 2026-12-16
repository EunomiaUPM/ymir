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

use axum::http::HeaderMap;

use ymir_core::errors::{Errors, Outcome};

use super::Extract;

impl Extract {
    /// The token of an `Authorization: GNAP <token>` header (RFC 9635 §7.2).
    pub fn gnap_token(headers: &HeaderMap) -> Outcome<String> {
        Self::authorization(headers, "GNAP")
            .ok_or_else(|| Errors::unauthorized("GNAP token missing"))
    }

    /// The token of an `Authorization: Bearer <token>` header (RFC 6750 §2.1).
    pub fn bearer_token(headers: &HeaderMap) -> Outcome<String> {
        Self::authorization(headers, "Bearer")
            .ok_or_else(|| Errors::unauthorized("Bearer token missing"))
    }

    /// The credentials of `Authorization` under `scheme`, which is case-insensitive
    /// (RFC 9110 §11.1).
    fn authorization(headers: &HeaderMap, scheme: &str) -> Option<String> {
        let value = headers.get("Authorization")?.to_str().ok()?;
        let (found, token) = value.split_once(' ')?;
        found
            .eq_ignore_ascii_case(scheme)
            .then(|| token.trim_start().to_string())
    }
}
