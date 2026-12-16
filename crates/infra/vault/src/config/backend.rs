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

use serde::{Deserialize, Serialize};

/// Which backend keeps the secrets, chosen in the YAML with `backend`.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "backend")]
pub enum VaultBackend {
    /// HashiCorp Vault, a KV v2 mount.
    #[serde(rename = "hashicorp")]
    HashiCorp { mount: String },
    /// JSON files in clear under `dir`: development or edge devices.
    #[serde(rename = "file")]
    File { dir: String },
}

impl Default for VaultBackend {
    fn default() -> Self {
        Self::File {
            dir: "/app/vault/store".to_string(),
        }
    }
}
