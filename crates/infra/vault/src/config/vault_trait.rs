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

use std::sync::Arc;

use tracing::warn;
use ymir_core::errors::Outcome;

use super::{VaultBackend, VaultConfig};
use crate::file::FileVault;
use crate::hashicorp::HashiCorpVault;
use crate::vault_trait::VaultTrait;

/// Configs that carry the `vault` block.
pub trait VaultConfigTrait {
    fn vault(&self) -> &VaultConfig;

    /// The vault this block describes. Files in production (`is_prod`) only warn: on edge devices
    /// a HashiCorp Vault may be too heavy, but the secrets stay in clear on disk. The boot opens it
    /// once.
    fn open_vault(&self, is_prod: bool) -> Outcome<Arc<dyn VaultTrait>> {
        match &self.vault().backend {
            VaultBackend::HashiCorp { mount } => Ok(Arc::new(HashiCorpVault::new(mount)?)),
            VaultBackend::File { dir } => {
                if is_prod {
                    warn!("Production on the file vault: the secrets are kept in clear on disk");
                }
                Ok(Arc::new(FileVault::new(dir)))
            }
        }
    }
}
