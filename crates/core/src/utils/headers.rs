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

//! HTTP headers: parsing a value, and the JSON and bearer header sets.

use http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use http::{HeaderMap, HeaderValue};

use crate::errors::{Errors, Outcome};

/// Parsing a string as a [`HeaderValue`].
pub trait ParseHeaderExt {
    /// The string as a [`HeaderValue`]; a parse error if it has characters a header cannot carry.
    fn parse_header(&self) -> Outcome<HeaderValue>;
}

impl ParseHeaderExt for str {
    fn parse_header(&self) -> Outcome<HeaderValue> {
        self.parse().map_err(|e| {
            Errors::parse(
                format!("Invalid header value: '{}'", self),
            ).with_source(e)
        })
    }
}

/// `Content-Type` and `Accept` set to JSON.
pub fn json_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
    headers
}

/// [`json_headers`] plus `Authorization: Bearer <token>`, sent per request instead of stored.
pub fn bearer_headers(token: &str) -> Outcome<HeaderMap> {
    let mut headers = json_headers();
    let value = HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|e| Errors::parse("Bearer token is not a valid header value").with_source(e))?;
    headers.insert(AUTHORIZATION, value);
    Ok(headers)
}
