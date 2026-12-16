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

use async_trait::async_trait;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use ymir_core::errors::Outcome;
use ymir_core::types::SecretPath;

use crate::seed::{self, SeedFile};

/// Where the secrets are kept. Works with JSON so it can be `dyn`; the typed `read` and `write`,
/// over a [`SecretPath`], are on `dyn VaultTrait`.
#[async_trait]
pub trait VaultTrait: Send + Sync {
    /// Whether the secrets are kept safe; the file vault keeps them in clear.
    fn keeps_secrets_safe(&self) -> bool;

    async fn read_value(&self, path: &str) -> Outcome<Value>;

    async fn write_value(&self, path: &str, secret: Value) -> Outcome<()>;

    /// Removes the secret at `path`; nothing when there is none.
    async fn delete_value(&self, path: &str) -> Outcome<()>;

    /// Gets the store ready to be written; nothing by default.
    async fn prepare(&self) -> Outcome<()> {
        Ok(())
    }

    /// Writes every seed file of `seed_dir`, replacing what the vault has.
    async fn seed_all(&self, seeds: &[SeedFile], seed_dir: &str) -> Outcome<()> {
        seed::seed(self, seeds, seed_dir, true).await
    }

    /// Writes only the missing ones, so what changed at runtime survives a new setup.
    async fn seed_missing(&self, seeds: &[SeedFile], seed_dir: &str) -> Outcome<()> {
        seed::seed(self, seeds, seed_dir, false).await
    }
}

impl dyn VaultTrait + '_ {
    pub async fn read<T: DeserializeOwned>(&self, at: &SecretPath<T>) -> Outcome<T> {
        Ok(serde_json::from_value(self.read_value(at.as_str()).await?)?)
    }

    pub async fn write<T: Serialize>(&self, at: &SecretPath<T>, secret: &T) -> Outcome<()> {
        let value = serde_json::to_value(secret)?;
        self.write_value(at.as_str(), value).await
    }
}
