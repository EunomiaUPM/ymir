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

//! `.example` files only seed the vault: secrets are stored and read under their name without the
//! suffix (files git ignores), and a `.example` is read only when its real file is missing.

use std::path::{Path, PathBuf};

/// Where a secret lives: its configured name without `.example`.
pub fn stored(name: &str) -> &str {
    name.strip_suffix(".example").unwrap_or(name)
}

/// `path`, or `path.example` when `path` does not exist and the example does.
pub fn or_example(path: &Path) -> PathBuf {
    if path.exists() {
        return path.to_path_buf();
    }
    let mut example = path.as_os_str().to_owned();
    example.push(".example");
    let example = PathBuf::from(example);
    if example.exists() {
        tracing::warn!(file = %path.display(), "Not found; using its .example");
        return example;
    }
    path.to_path_buf()
}
