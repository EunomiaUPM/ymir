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

use ymir_core::errors::{Errors, Outcome};
use super::HashAlg;
use serde::Serialize;

/// The JCS form of a value; only [`Canon::new`] builds one, so its bytes are canonical.
pub struct Canon {
    value: String,
    ld_context: Option<serde_json::Value>,
}

impl Canon {
    pub fn new<T>(value: &T) -> Outcome<Self>
    where
        T: Serialize + ?Sized,
    {
        let json = serde_json::to_value(value)?;

        // Copied as it is: URLs or embedded contexts.
        let ld_context = json.get("@context").cloned();

        let value = json_canon::to_string(&json)
            .map_err(|e| Errors::parse("canonicalization failed").with_source(e))?;
        Ok(Canon { value, ld_context })
    }
}

impl AsRef<[u8]> for Canon {
    fn as_ref(&self) -> &[u8] {
        self.value.as_bytes()
    }
}

impl Canon {
    pub fn as_str(&self) -> &str {
        &self.value
    }
    pub fn as_bytes(&self) -> &[u8] {
        self.value.as_bytes()
    }
    pub fn ld_context(&self) -> Option<&serde_json::Value> {
        self.ld_context.as_ref()
    }
    /// The raw hash of the canonical form; callers format it (SRI, hex, ...).
    pub fn digest(&self, alg: HashAlg) -> Vec<u8> {
        alg.digest(self.as_bytes())
    }
}
