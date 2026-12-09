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

use std::collections::HashMap;
use std::path::PathBuf;

use async_trait::async_trait;
use sea_orm::DatabaseConnection;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::example::{or_example, stored};
use crate::{DbPoolConnector, VaultTrait};
use ymir_config::traits::DatabaseConfigTrait;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::secrets::{DbSecrets, StringHelper};
use ymir_core::utils::{expect_from_env, read, read_json, write_json};
use ymir_crypto::PemHelper;

/// Sandbox Vault service backed by the local filesystem.
///
/// Emulates the Key-Value (KV2) behavior of a real Vault instance by translating paths
/// into flat JSON files inside a designated development directory.
pub struct FakeVaultService {
    path: PathBuf,
    db_path: String,
}

impl FakeVaultService {
    pub fn new() -> Outcome<Self> {
        let path = std::env::var("VAULT_PATH")
            .map_err(|e| Errors::vault("VAULT_PATH env var not set", Some(Box::new(e))))?;
        let db_path = std::env::var("VAULT_APP_DB")
            .map_err(|e| Errors::vault("VAULT_APP_DB env var not set", Some(Box::new(e))))?;
        Ok(Self::from_paths(path, db_path))
    }

    pub fn from_paths(path: impl Into<PathBuf>, db_path: impl Into<String>) -> Self {
        FakeVaultService {
            path: path.into(),
            db_path: db_path.into(),
        }
    }
}

#[async_trait]
impl VaultTrait for FakeVaultService {
    async fn read<T>(&self, _mount: Option<&str>, path: &str) -> Outcome<T>
    where
        T: DeserializeOwned + Send,
    {
        // let path = self.path.join(path);
        let path = or_example(&self.path.join(stored(path)));
        read_json(path)
    }

    async fn basic_read(&self, _mount: Option<&str>, path: &str) -> Outcome<Value> {
        // let path = self.path.join(path);
        let path = or_example(&self.path.join(stored(path)));
        read_json(path)
    }

    async fn write<T>(&self, _mount: Option<&str>, path: &str, secret: &T) -> Outcome<()>
    where
        T: Serialize + Send + Sync,
    {
        let path = self.path.join(stored(path));
        write_json(path, secret)
    }

    async fn delete(&self, _mount: Option<&str>, path: &str) -> Outcome<()> {
        let target = self.path.join(stored(path));
        if target.exists() {
            std::fs::remove_file(&target).map_err(|e| {
                Errors::vault(
                    format!("Error deleting fake vault secret at {}", target.display()),
                    Some(Box::new(e)),
                )
            })?;
        }
        Ok(())
    }

    async fn write_all_secrets(&self, map: Option<HashMap<String, Value>>) -> Outcome<()> {
        if map.is_none() {
            self.write_all_pems(true)?;
        }

        Ok(())
    }

    async fn write_missing_secrets(&self, map: Option<HashMap<String, Value>>) -> Outcome<()> {
        if map.is_none() {
            self.write_all_pems(false)?;
        }
        Ok(())
    }

    async fn check_mount(&self) -> Outcome<()> {
        Ok(())
    }

    async fn get_db_connection<T>(&self, config: &T) -> Outcome<DatabaseConnection>
    where
        T: DatabaseConfigTrait + Send + Sync,
    {
        // let path = self.path.join(&self.db_path);
        let path = or_example(&self.path.join(stored(&self.db_path)));

        let db_secrets: DbSecrets = read_json(path)?;
        DbPoolConnector::connect(config.get_full_db_url(&db_secrets)).await
    }
}

impl FakeVaultService {
    /// Without `overwrite`, a secret already written is kept.
    fn write_all_pems(&self, overwrite: bool) -> Outcome<()> {
        let priv_key = expect_from_env("VAULT_APP_PRIV_KEY");
        let pub_key = expect_from_env("VAULT_APP_PUB_PKEY");
        let cert = expect_from_env("VAULT_APP_CERT");

        if self.writes(&priv_key, overwrite) {
            self.write_parsed_key_pem(&priv_key, PemHelper::priv_from_pem)?;
        }
        if self.writes(&pub_key, overwrite) {
            self.write_parsed_key_pem(&pub_key, PemHelper::pub_from_pem)?;
        }
        if self.writes(&cert, overwrite) {
            self.write_pem(&cert)?;
        }
        Ok(())
    }

    /// Whether to write `json_file`: always with `overwrite`, else only when it is not there.
    fn writes(&self, json_file: &str, overwrite: bool) -> bool {
        let exists = self.path.join(stored(json_file)).exists();
        if exists && !overwrite {
            tracing::info!(secret = stored(json_file), "Already in the vault, kept");
        }
        overwrite || !exists
    }
    fn write_pem(&self, json_file: &str) -> Outcome<()> {
        // let pem_file = Self::json_to_pem_extension(&json_file);
        // let path = self.path.join(pem_file);
        let pem_file = Self::json_to_pem_extension(stored(json_file));
        let path = or_example(&self.path.join(pem_file));
        let pem = read(path)?;

        let value = StringHelper::new(pem);

        // write_json(self.path.join(json_file), &value)
        write_json(self.path.join(stored(json_file)), &value)
    }
    fn write_parsed_key_pem<T>(&self, json_file: &str, parser: T) -> Outcome<()>
    where
        T: FnOnce(&str) -> Outcome<PemHelper>,
    {
        // let pem_file = Self::json_to_pem_extension(json_file);
        // let path = self.path.join(pem_file);
        let pem_file = Self::json_to_pem_extension(stored(json_file));
        let path = or_example(&self.path.join(pem_file));
        let pem = read(path)?;
        let value = parser(&pem)?;
        // write_json(self.path.join(json_file), &value)
        write_json(self.path.join(stored(json_file)), &value)
    }
    pub fn json_to_pem_extension(s: &str) -> String {
        s.replace(".json", ".pem")
    }
}
