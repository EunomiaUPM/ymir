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

//! URNs, URLs and their parts (query parameters, base).

use std::str::FromStr;

use url::Url;
use urn::Urn;
use uuid::Uuid;

use crate::errors::{BadFormat, Errors, Outcome};

/// Returns the given URN, or a new `urn:uuid:<v4>`.
pub fn urn_or_new(optional_urn: Option<Urn>) -> Urn {
    optional_urn.unwrap_or_else(|| generate_uuid_urn("uuid"))
}

/// New `urn:<prefix>:<v4>`.
pub fn generate_uuid_urn(prefix: &str) -> Urn {
    Urn::from_str(&format!("urn:{}:{}", prefix, Uuid::new_v4()))
        .expect("UUID URN is always valid")
}

/// Parses a string slice into a `Urn`.
pub fn parse_urn(s: &str) -> Outcome<Urn> {
    s.parse::<Urn>()
        .map_err(|e| Errors::format(BadFormat::Received, format!("invalid URN '{s}'")).with_source(e))
}

/// Parses a string slice into a `Url`.
pub fn parse_url(s: &str) -> Outcome<Url> {
    Url::parse(s).map_err(|e| Errors::format(BadFormat::Unknown, "Invalid URL").with_source(e))
}

/// Extension trait for parsing string slices into URNs.
pub trait ParseUrnExt {
    /// Parses the string slice into a `Urn`.
    fn parse_urn(&self) -> Outcome<Urn>;
}

impl ParseUrnExt for str {
    fn parse_urn(&self) -> Outcome<Urn> {
        parse_urn(self)
    }
}

/// The value of the query parameter `param_name`; a format error if it is missing.
pub fn get_query_param(parsed_uri: &Url, param_name: &str) -> Outcome<String> {
    parsed_uri
        .query_pairs()
        .find(|(k, _)| k == param_name)
        .map(|(_, v)| v.into_owned())
        .ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                format!("Missing query parameter '{}'", param_name),
            )
        })
}

/// The scheme and host of a URL (`https://host:port`), without the path.
pub fn base_url(input: &str) -> String {
    let slashes: Vec<usize> = input.match_indices('/').map(|(i, _)| i).collect();

    if slashes.len() < 3 {
        return input.to_string();
    }

    let cut_index = slashes[2];

    input[..cut_index].to_string()
}
