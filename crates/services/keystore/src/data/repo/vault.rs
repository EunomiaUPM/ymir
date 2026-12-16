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

//! Secrets with their values in the vault (whichever the agent has) and their metadata in the
//! database.

use std::collections::HashMap;
use std::sync::Arc;

use futures_util::future::try_join_all;
use serde_json::Value;
use ymir_core::errors::Outcome;
use ymir_core::types::SecretPath;
use ymir_vault::VaultTrait;

use crate::data::repo::traits::{SecretMetadataRepoTrait, SecretRepoTrait};
use crate::entities::{
    EditSecretCommand, Entry, Key, Metadata, NewSecretCommand, PrefixFilter, SecretEntry,
    SecretValue,
};

pub struct VaultSecretRepo {
    vault: Arc<dyn VaultTrait>,
    metadata: Arc<dyn SecretMetadataRepoTrait>,
}

impl VaultSecretRepo {
    pub fn new(vault: Arc<dyn VaultTrait>, metadata: Arc<dyn SecretMetadataRepoTrait>) -> Self {
        Self { vault, metadata }
    }

    /// Where the value of a user's secret lives in the vault. `Key` has no `.` or `..` segments.
    fn path(user_id: &str, key: &Key) -> SecretPath<HashMap<String, Value>> {
        SecretPath::owned(format!(
            "{}/{}",
            user_id,
            key.as_str().trim_start_matches('/')
        ))
    }

    async fn read_value(&self, metadata: &Metadata) -> Outcome<SecretValue> {
        let map = self
            .vault
            .read(&Self::path(&metadata.user_id, &metadata.key))
            .await?;
        Ok(SecretValue::new(
            map.get("value").cloned().unwrap_or(Value::Null),
        ))
    }

    async fn write_value(&self, user_id: &str, key: &Key, value: &SecretValue) -> Outcome<()> {
        let map = HashMap::from([("value".to_string(), value.expose().clone())]);
        self.vault.write(&Self::path(user_id, key), &map).await
    }

    async fn with_value(&self, metadata: Metadata) -> Outcome<SecretEntry> {
        let value = self.read_value(&metadata).await?;
        Ok(Entry { metadata, value })
    }
}

#[async_trait::async_trait]
impl SecretRepoTrait for VaultSecretRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_all_secrets(&self, filter: &PrefixFilter) -> Outcome<Vec<Metadata>> {
        self.metadata.get_all(filter).await
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn count_secrets(&self, filter: &PrefixFilter) -> Outcome<u64> {
        self.metadata.count(filter).await
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_batch_secrets(&self, user_id: &str, keys: &[Key]) -> Outcome<Vec<SecretEntry>> {
        let found = self.metadata.get_batch(user_id, keys).await?;
        try_join_all(found.into_iter().map(|metadata| self.with_value(metadata))).await
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_secret_by_key(&self, user_id: &str, key: &Key) -> Outcome<Option<SecretEntry>> {
        match self.metadata.get_by_key(user_id, key).await? {
            Some(metadata) => Ok(Some(self.with_value(metadata).await?)),
            None => Ok(None),
        }
    }

    /// The row first, so an existing key fails before its value is touched.
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_secret(&self, user_id: &str, cmd: &NewSecretCommand) -> Outcome<SecretEntry> {
        let metadata = self
            .metadata
            .create(user_id, &cmd.key, cmd.description.clone())
            .await?;
        if let Err(e) = self.write_value(user_id, &cmd.key, &cmd.value).await {
            // Without its value the row would be a secret that cannot be read.
            let _ = self.metadata.delete(user_id, &cmd.key).await;
            return Err(e);
        }
        Ok(Entry {
            metadata,
            value: cmd.value.clone(),
        })
    }

    /// The row first: a stale version fails before the value is touched.
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn put_secret(
        &self,
        user_id: &str,
        key: &Key,
        cmd: &EditSecretCommand,
    ) -> Outcome<SecretEntry> {
        let metadata = self
            .metadata
            .update(user_id, key, cmd.expected_version, cmd.description.clone())
            .await?;
        self.write_value(user_id, key, &cmd.value).await?;
        Ok(Entry {
            metadata,
            value: cmd.value.clone(),
        })
    }

    /// The row, then the value in the vault.
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn delete_secret(&self, user_id: &str, key: &Key) -> Outcome<()> {
        self.metadata.delete(user_id, key).await?;
        self.vault
            .delete_value(Self::path(user_id, key).as_str())
            .await
    }
}
