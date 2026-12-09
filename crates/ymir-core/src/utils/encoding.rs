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

//! Base64 and hex, and the serde helpers for binary fields (base64 bytes, hex 32-byte hashes).
//!
//! ```rust,ignore
//! #[derive(Serialize, Deserialize)]
//! struct Evidence {
//!     #[serde(serialize_with = "serialize_bytes_b64", deserialize_with = "deserialize_b64_bytes")]
//!     payload: Bytes,
//!     #[serde(serialize_with = "serialize_hash_hex")]
//!     digest: [u8; 32],
//! }
//! ```

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use bytes::Bytes;
use serde::{Deserialize, Deserializer, Serializer};
use crate::errors::{Errors, Outcome};

// ===== Base64 ====================================================================================

/// Decodes base64url without padding.
pub fn decode_url_safe_no_pad(data: &str) -> Outcome<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(data).map_err(|e| {
        Errors::parse(
            format!("Unable to decode url safe no pad: {}", data),
        ).with_source(e)
    })
}

/// Encodes as base64url without padding.
pub fn encode_url_safe_no_pad(data: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(data)
}

pub fn decode_std_b64(data: &str) -> Outcome<Vec<u8>> {
    STANDARD
        .decode(data)
        .map_err(|e| Errors::parse("Invalid base64").with_source(e))
}

// ===== Serde helpers =============================================================================

/// Serializes bytes as a base64 string.
pub fn serialize_bytes_b64<S: Serializer>(b: &Bytes, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&STANDARD.encode(b))
}

/// Serializes optional bytes as a base64 string, or `null`.
pub fn serialize_opt_bytes_b64<S: Serializer>(b: &Option<Bytes>, s: S) -> Result<S::Ok, S::Error> {
    match b {
        Some(v) => s.serialize_some(&STANDARD.encode(v)),
        None => s.serialize_none(),
    }
}

/// Lowercase hex encoding of a 32-byte hash.
pub fn bytes_to_hex(h: &[u8; 32]) -> String {
    use std::fmt::Write;
    let mut buf = String::with_capacity(64);
    for b in h {
        write!(buf, "{b:02x}").unwrap();
    }
    buf
}

/// Serializes a 32-byte hash as a lowercase hex string.
pub fn serialize_hash_hex<S: Serializer>(h: &[u8; 32], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&bytes_to_hex(h))
}

/// Serializes an optional 32-byte hash as a lowercase hex string, or `null`.
pub fn serialize_opt_hash_hex<S: Serializer>(
    h: &Option<[u8; 32]>,
    s: S,
) -> Result<S::Ok, S::Error> {
    match h {
        Some(v) => s.serialize_some(&bytes_to_hex(v)),
        None => s.serialize_none(),
    }
}

/// Deserializes a base64 string into bytes.
pub fn deserialize_b64_bytes<'de, D: Deserializer<'de>>(d: D) -> Result<Bytes, D::Error> {
    let s = String::deserialize(d)?;
    decode_std_b64(&s)
        .map(Bytes::from)
        .map_err(serde::de::Error::custom)
}
