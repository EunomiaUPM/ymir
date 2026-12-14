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

use ymir_config::types::VaultConfig;
use ymir_core::errors::Outcome;
use ymir_crypto::keys::{KeyPem, PrivateKey};

use crate::seed::{self, SeedFile};

/// Where the secrets are kept. Works with JSON so it can be `dyn`; the typed `read` and `write`
/// are on `dyn VaultTrait`.
#[async_trait]
pub trait VaultTrait: Send + Sync {
    /// The `vault` block it was built from: the path of each secret.
    fn config(&self) -> &VaultConfig;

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

    /// Writes every seed file, replacing what the vault has.
    async fn seed_all(&self, seeds: &[SeedFile]) -> Outcome<()> {
        seed::seed(self, seeds, true).await
    }

    /// Writes only the missing ones, so what changed at runtime survives a new setup.
    async fn seed_missing(&self, seeds: &[SeedFile]) -> Outcome<()> {
        seed::seed(self, seeds, false).await
    }
}

impl dyn VaultTrait + '_ {
    pub async fn read<T: DeserializeOwned>(&self, path: &str) -> Outcome<T> {
        Ok(serde_json::from_value(self.read_value(path).await?)?)
    }

    pub async fn write<T: Serialize>(&self, path: &str, secret: &T) -> Outcome<()> {
        let value = serde_json::to_value(secret)?;
        self.write_value(path, value).await
    }

    /// The agent's identity key, which its issuer and verifier sign with.
    pub async fn identity_key(&self) -> Outcome<PrivateKey> {
        let pem: KeyPem = self.read(&self.config().paths.identity.private_key).await?;
        PrivateKey::try_from(pem)
    }
}
