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

use async_trait::async_trait;
use serde_json::Value;
use tracing::info;
use vaultrs::api::sys::requests::EnableEngineRequestBuilder;
use vaultrs::client::{VaultClient, VaultClientSettingsBuilder};
use vaultrs::kv2;
use vaultrs::sys::mount;

use ymir_config::types::VaultConfig;
use ymir_core::errors::{Errors, Outcome};

use crate::errors::VaultErrors;
use crate::vault_trait::VaultTrait;

/// Secrets in a HashiCorp Vault KV v2 mount. The connection (address, token, TLS) comes from
/// HashiCorp's own variables: `VAULT_ADDR`, `VAULT_TOKEN`, `VAULT_CACERT`…
pub struct HashiCorpVault {
    client: VaultClient,
    config: VaultConfig,
}

impl HashiCorpVault {
    pub fn new(config: &VaultConfig) -> Outcome<Self> {
        let settings = VaultClientSettingsBuilder::default()
            .build()
            .map_err(|e| Errors::vault("Error creating vault settings").with_source(e))?;
        let client = VaultClient::new(settings)
            .map_err(|e| Errors::vault("Error building the vault client").with_source(e))?;
        Ok(Self {
            client,
            config: config.clone(),
        })
    }
}

#[async_trait]
impl VaultTrait for HashiCorpVault {
    fn config(&self) -> &VaultConfig {
        &self.config
    }

    fn keeps_secrets_safe(&self) -> bool {
        true
    }

    async fn read_value(&self, path: &str) -> Outcome<Value> {
        let mount = &self.config.mount;
        kv2::read(&self.client, mount, path).await.map_err(|e| {
            Errors::vault(format!("Error reading from vault at {mount}/{path}")).with_source(e)
        })
    }

    async fn write_value(&self, path: &str, secret: Value) -> Outcome<()> {
        let mount = &self.config.mount;
        kv2::set(&self.client, mount, path, &secret).await.map_err(|e| {
            Errors::vault(format!("Error writing to vault at {mount}/{path}")).with_source(e)
        })?;
        Ok(())
    }

    /// Removes every version of the secret and its metadata.
    async fn delete_value(&self, path: &str) -> Outcome<()> {
        let mount = &self.config.mount;
        kv2::delete_metadata(&self.client, mount, path).await.map_err(|e| {
            Errors::vault(format!("Error deleting from vault at {mount}/{path}")).with_source(e)
        })
    }

    /// Creates the KV v2 mount when it is not there.
    async fn prepare(&self) -> Outcome<()> {
        let mount = &self.config.mount;
        let existing = mount::list(&self.client)
            .await
            .map_err(|e| Errors::vault("Error listing mounts").with_source(e))?;
        if existing.contains_key(&format!("{mount}/")) {
            info!("Mount '{mount}' already exists");
            return Ok(());
        }
        let options = HashMap::from([("version".to_string(), "2".to_string())]);
        let mut request = EnableEngineRequestBuilder::default();
        mount::enable(&self.client, mount, "kv", Some(request.options(options)))
            .await
            .map_err(|e| Errors::vault(format!("Error creating mount '{mount}'")).with_source(e))?;
        info!("Mount '{mount}' created");
        Ok(())
    }
}
