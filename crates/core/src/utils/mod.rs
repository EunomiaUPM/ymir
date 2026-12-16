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

//! Small helpers shared by every crate, grouped by topic and re-exported here (`utils::X`).

mod encoding;
mod headers;
mod io;
mod required;
mod token;
mod uri;

pub use encoding::{
    bytes_to_hex, decode_std_b64, decode_url_safe_no_pad, deserialize_b64_bytes,
    encode_url_safe_no_pad, serialize_bytes_b64, serialize_hash_hex, serialize_opt_bytes_b64,
    serialize_opt_hash_hex,
};
pub use headers::{ParseHeaderExt, bearer_headers, json_headers};
pub use io::{expect_from_env, read, read_json, write, write_json};
pub use required::{Missing, Present, require_field};
pub use token::{create_opaque_token, ensure_active, ensure_not_expired, hash_token};
pub use uri::{
    ParseUrnExt, base_url, generate_uuid_urn, get_query_param, parse_url, parse_urn, urn_or_new,
};
