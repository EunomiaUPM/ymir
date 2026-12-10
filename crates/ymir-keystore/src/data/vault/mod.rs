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
use std::sync::Arc;

use futures_util::future::try_join_all;
use serde_json::Value;
use ymir_core::errors::Outcome;
use ymir_vault::{VaultService, VaultTrait};

use crate::data::repo::secrets::SecretRepoTrait;
use crate::entities::commands::{EditSecretCommand, NewSecretCommand};
use crate::entities::entry::{Entry, SecretEntry};
use crate::entities::filters::PrefixFilter;
use crate::entities::key::Key;
use crate::entities::secret_value::SecretValue;

/// Object-safe Vault KV2 operations required by `VaultSecretRepo`.
#[mockall::automock]
#[async_trait::async_trait]
pub trait SecretBackendTrait: Send + Sync + 'static {
    async fn read_secret_map(&self, path: &str) -> Outcome<HashMap<String, Value>>;
    async fn write_secret_map(&self, path: &str, secret: &HashMap<String, Value>) -> Outcome<()>;
    async fn delete_secret_path(&self, path: &str) -> Outcome<()>;
}

#[async_trait::async_trait]
impl SecretBackendTrait for VaultService {
    async fn read_secret_map(&self, path: &str) -> Outcome<HashMap<String, Value>> {
        self.read(None, path).await
    }

    async fn write_secret_map(&self, path: &str, secret: &HashMap<String, Value>) -> Outcome<()> {
        self.write(None, path, secret).await
    }

    async fn delete_secret_path(&self, path: &str) -> Outcome<()> {
        self.delete(None, path).await
    }
}

pub struct VaultSecretRepo {
    backend: Arc<dyn SecretBackendTrait>,
    repo: Arc<dyn SecretRepoTrait>,
}

impl VaultSecretRepo {
    pub fn new(vault_service: Arc<VaultService>, repo: Arc<dyn SecretRepoTrait>) -> Self {
        assert!(
            matches!(*vault_service, VaultService::Real(_)),
            "VaultService must be Real for VaultSecretRepo"
        );
        Self::with_backend(vault_service, repo)
    }

    pub fn with_backend(
        backend: Arc<dyn SecretBackendTrait>,
        repo: Arc<dyn SecretRepoTrait>,
    ) -> Self {
        Self { backend, repo }
    }

    fn vault_path(user_id: &str, key: &Key) -> String {
        format!("{}/{}", user_id, key.as_str().trim_start_matches('/'))
    }

    async fn vault_read(&self, user_id: &str, key: &Key) -> Outcome<SecretValue> {
        let path = Self::vault_path(user_id, key);
        let map = self.backend.read_secret_map(&path).await?;
        let inner = map.get("value").cloned().unwrap_or(Value::Null);
        Ok(SecretValue::new(inner))
    }

    async fn vault_write(&self, user_id: &str, key: &Key, value: &SecretValue) -> Outcome<()> {
        let path = Self::vault_path(user_id, key);
        let mut map = HashMap::new();
        map.insert("value".to_string(), value.expose().clone());
        self.backend.write_secret_map(&path, &map).await
    }

    async fn vault_delete(&self, user_id: &str, key: &Key) -> Outcome<()> {
        let path = Self::vault_path(user_id, key);
        self.backend.delete_secret_path(&path).await
    }

    async fn hydrate(&self, entries: Vec<SecretEntry>) -> Outcome<Vec<SecretEntry>> {
        let futures = entries.into_iter().map(|entry| async move {
            let value = self
                .vault_read(&entry.metadata.user_id, &entry.metadata.key)
                .await?;
            Ok::<SecretEntry, ymir_core::errors::Errors>(Entry {
                metadata: entry.metadata,
                value,
            })
        });
        try_join_all(futures).await
    }
}

#[async_trait::async_trait]
impl SecretRepoTrait for VaultSecretRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_all_secrets(&self, filter: &PrefixFilter) -> Outcome<Vec<SecretEntry>> {
        // Listings only expose masked values (`*****`), avoiding N+1 Vault round-trips.
        self.repo.get_all_secrets(filter).await
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn count_secrets(&self, filter: &PrefixFilter) -> Outcome<u64> {
        self.repo.count_secrets(filter).await
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_batch_secrets(&self, user_id: &str, keys: &[Key]) -> Outcome<Vec<SecretEntry>> {
        let entries = self.repo.get_batch_secrets(user_id, keys).await?;
        self.hydrate(entries).await
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_secret_by_key(&self, user_id: &str, key: &Key) -> Outcome<Option<SecretEntry>> {
        let Some(entry) = self.repo.get_secret_by_key(user_id, key).await? else {
            return Ok(None);
        };
        let value = self.vault_read(user_id, &entry.metadata.key).await?;
        Ok(Some(Entry {
            metadata: entry.metadata,
            value,
        }))
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_secret(
        &self,
        user_id: &str,
        new_model: &NewSecretCommand,
    ) -> Outcome<SecretEntry> {
        // DB first: rejects duplicates (409) before writing Vault; compensates DB row on Vault failure.
        let mut entry_model = new_model.clone();
        entry_model.value = SecretValue::new(Value::String("vault".to_string()));
        let created = self.repo.create_secret(user_id, &entry_model).await?;
        if let Err(err) = self
            .vault_write(user_id, &new_model.key, &new_model.value)
            .await
        {
            let _ = self.repo.delete_secret(user_id, &new_model.key).await;
            return Err(err);
        }
        Ok(Entry {
            metadata: created.metadata,
            value: new_model.value.clone(),
        })
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn put_secret(
        &self,
        user_id: &str,
        key: &Key,
        edit_model: &EditSecretCommand,
    ) -> Outcome<SecretEntry> {
        let mut entry_model = edit_model.clone();
        entry_model.value = SecretValue::new(Value::String("vault".to_string()));
        let entry = self.repo.put_secret(user_id, key, &entry_model).await?;
        self.vault_write(user_id, key, &edit_model.value).await?;
        Ok(Entry {
            metadata: entry.metadata,
            value: edit_model.value.clone(),
        })
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn delete_secret(&self, user_id: &str, key: &Key) -> Outcome<()> {
        self.repo.delete_secret(user_id, key).await?;
        self.vault_delete(user_id, key).await
    }
}
