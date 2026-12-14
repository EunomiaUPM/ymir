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

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::Value;

use ymir_config::types::VaultConfig;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::utils::{read_json, write_json};

use crate::errors::VaultErrors;

use crate::vault_trait::VaultTrait;

/// Secrets as JSON files in `<seed_dir>/store`, in clear: development or edge devices.
pub struct FileVault {
    config: VaultConfig,
    dir: PathBuf,
}

impl FileVault {
    pub fn new(config: &VaultConfig) -> Self {
        Self {
            dir: PathBuf::from(&config.seed_dir).join("store"),
            config: config.clone(),
        }
    }

    /// The file of `path`, which must stay inside the store: no `.` or `..` segments.
    fn file(&self, path: &str) -> Outcome<PathBuf> {
        let leaves = path.split(['/', '\\']).any(|segment| segment == "." || segment == "..");
        if leaves {
            return Err(Errors::vault(format!("Vault path {path} leaves the store")));
        }
        Ok(self.dir.join(format!("{path}.json")))
    }
}

#[async_trait]
impl VaultTrait for FileVault {
    fn config(&self) -> &VaultConfig {
        &self.config
    }

    fn keeps_secrets_safe(&self) -> bool {
        false
    }

    async fn read_value(&self, path: &str) -> Outcome<Value> {
        read_json(self.file(path)?)
    }

    async fn write_value(&self, path: &str, secret: Value) -> Outcome<()> {
        let file = self.file(path)?;
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                Errors::write(parent.display().to_string(), "Unable to create the vault folder")
                    .with_source(e)
            })?;
        }
        write_json(file, &secret)
    }

    async fn delete_value(&self, path: &str) -> Outcome<()> {
        let file = self.file(path)?;
        match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Errors::write(
                file.display().to_string(),
                "Unable to delete the vault file",
            )
            .with_source(e)),
            _ => Ok(()),
        }
    }
}
