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


//! Which vault keeps the agent's secrets. The connection to a HashiCorp Vault (`VAULT_ADDR`,
//! `VAULT_TOKEN`, its TLS) keeps HashiCorp's own variables.

use serde::{Deserialize, Serialize};

use super::{VaultBackend, VaultConfigTrait};

/// The `vault` block: the backend that keeps the secrets, and where `setup` reads the seeds from.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct VaultConfig {
    #[serde(flatten)]
    pub backend: VaultBackend,
    /// Local folder with `config/` and `secrets/`, read by `setup` to fill the vault.
    pub seed_dir: String,
}

impl Default for VaultConfig {
    fn default() -> Self {
        Self {
            backend: VaultBackend::default(),
            seed_dir: "/app/vault".to_string(),
        }
    }
}

impl VaultConfigTrait for VaultConfig {
    fn vault(&self) -> &VaultConfig {
        self
    }
}
