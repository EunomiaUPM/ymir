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

use ymir_config::traits::{ConnectionConfigTrait, VaultConfigTrait};
use tracing::warn;

use ymir_core::errors::Outcome;

use crate::file::FileVault;
use crate::hashicorp::HashiCorpVault;
use crate::vault_trait::VaultTrait;

/// Builds the vault a config asks for; the boot calls it once.
pub struct VaultSelector;

impl VaultSelector {
    /// HashiCorp when `is_vault_real`, files otherwise. Files in production only warn: on edge
    /// devices a HashiCorp Vault may be too heavy, but the secrets stay in clear on disk.
    pub fn select(
        config: &(impl ConnectionConfigTrait + VaultConfigTrait),
    ) -> Outcome<Arc<dyn VaultTrait>> {
        if config.is_vault_real() {
            return Ok(Arc::new(HashiCorpVault::new(config.vault())?));
        }
        if config.is_prod() {
            warn!("Production on the file vault: the secrets are kept in clear on disk");
        }
        Ok(Arc::new(FileVault::new(config.vault())))
    }
}
