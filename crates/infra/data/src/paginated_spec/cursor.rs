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

//! Opaque cursor: URL-safe base64 over `<RFC 3339 timestamp>#<id>`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeZone, Utc};
use ymir_core::errors::{BadFormat, Errors, Outcome};

use crate::Keyset;

/// Encodes and decodes the `nextCursor` of a listing.
pub struct Cursor;

impl Cursor {
    /// Cursor resuming right after the row with this sort timestamp and id.
    pub fn encode<Tz: TimeZone>(timestamp: &DateTime<Tz>, id: &str) -> String
    where
        Tz::Offset: std::fmt::Display,
    {
        URL_SAFE_NO_PAD.encode(format!("{}#{id}", timestamp.to_rfc3339()))
    }

    /// The keyset a cursor stands for; anything malformed is a 400.
    pub fn decode(cursor: &str) -> Outcome<Keyset> {
        let invalid = || Errors::format(BadFormat::Received, "invalid cursor");
        let bytes = URL_SAFE_NO_PAD
            .decode(cursor)
            .map_err(|e| invalid().with_source(e))?;
        let text = String::from_utf8(bytes).map_err(|e| invalid().with_source(e))?;
        let (timestamp, id) = text.split_once('#').ok_or_else(invalid)?;
        let timestamp =
            DateTime::parse_from_rfc3339(timestamp).map_err(|e| invalid().with_source(e))?;
        Ok(Keyset {
            timestamp: timestamp.with_timezone(&Utc),
            id: id.to_string(),
        })
    }
}
