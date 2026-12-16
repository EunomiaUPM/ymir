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

//! Files (text and JSON) and environment variables.

use std::path::Path;
use std::{env, fs};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::errors::{Errors, Outcome};

// ===== Files =====================================================================================

/// Reads a file as text.
pub fn read<P>(path: P) -> Outcome<String>
where
    P: AsRef<Path>,
{
    let path_ref = path.as_ref();

    fs::read_to_string(path_ref).map_err(|e| {
        Errors::read(
            path_ref.display().to_string(),
            format!("Unable to read file: {}", path_ref.display()),
        )
        .with_source(e)
    })
}

/// Writes text to a file.
pub fn write<P>(path: P, content: String) -> Outcome<()>
where
    P: AsRef<Path>,
{
    let path_ref = path.as_ref();

    fs::write(path_ref, content).map_err(|e| {
        Errors::write(
            path_ref.display().to_string(),
            format!("Unable to write file: {}", path_ref.display()),
        )
        .with_source(e)
    })
}

// ===== JSON files ================================================================================

/// Reads a JSON file into `T`.
pub fn read_json<T, P>(path: P) -> Outcome<T>
where
    T: DeserializeOwned,
    P: AsRef<Path>,
{
    let data = read(path)?;
    serde_json::from_str(&data)
        .map_err(|e| Errors::parse("Unable to parse JSON from file").with_source(e))
}

/// Writes `value` to a file as pretty-printed JSON.
pub fn write_json<T, P>(path: P, value: &T) -> Outcome<()>
where
    T: Serialize,
    P: AsRef<Path>,
{
    let data = serde_json::to_string_pretty(value)
        .map_err(|e| Errors::parse("Unable to serialize value to JSON").with_source(e))?;
    write(path, data)
}

// ===== Environment ===============================================================================

/// The value of an environment variable; panics if it is not set.
pub fn expect_from_env(env: &str) -> String {
    env::var(env).unwrap_or_else(|_| panic!("Environment variable {env} not set"))
}
