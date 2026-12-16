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

//! Parameter store.

use crate::entities::Entry;
use crate::entities::PrefixFilter;
use crate::entities::Version;
use crate::entities::{EditParameterCommand, NewParameterCommand};
use crate::entities::{Key, KeyPrefix};
use serde_json::Value;
use ymir_core::errors::Outcome;
use ymir_core::types::access::UserInfo;

/// Per-user parameters, the non-secret settings connectors and services read.
#[async_trait::async_trait]
pub trait ParameterStoreTrait: Send + Sync {
    /// Stores a new parameter of the caller.
    async fn create(
        &self,
        user: &UserInfo,
        cmd: &NewParameterCommand<Value>,
    ) -> Outcome<Entry<Value>>;

    /// 404 when the key does not exist for the caller.
    async fn read(&self, user: &UserInfo, key: &Key) -> Outcome<Entry<Value>>;

    /// Replaces the value; fails when `expected_version` is stale.
    async fn update(
        &self,
        user: &UserInfo,
        key: &Key,
        cmd: &EditParameterCommand<Value>,
        actor: &str,
    ) -> Outcome<Version>;

    async fn delete(&self, user: &UserInfo, key: &Key) -> Outcome<()>;

    /// Parameters under the filter's prefix.
    async fn list(&self, user: &UserInfo, filter: &PrefixFilter) -> Outcome<Vec<Entry<Value>>>;

    /// Parameters found among `keys`; missing ones are left out.
    async fn batch(&self, user: &UserInfo, keys: &[Key]) -> Outcome<Vec<Entry<Value>>>;

    /// Creates the parameter, or replaces its value over the version stored now; audited either
    /// way. For values the agent owns, not for edits of a user (which must say what they read).
    async fn upsert(
        &self,
        user: &UserInfo,
        key: &Key,
        value: Value,
        description: &str,
        actor: &str,
    ) -> Outcome<Version> {
        let found = self.batch(user, std::slice::from_ref(key)).await?;
        let description = Some(description.to_string());
        match found.into_iter().next() {
            None => {
                let cmd = NewParameterCommand {
                    key: key.clone(),
                    value,
                    description,
                };
                Ok(self.create(user, &cmd).await?.metadata.version)
            }
            Some(entry) => {
                let cmd = EditParameterCommand {
                    value,
                    expected_version: entry.metadata.version,
                    description,
                };
                self.update(user, key, &cmd, actor).await
            }
        }
    }

    async fn list_by_prefix(
        &self,
        user: &UserInfo,
        prefix: &KeyPrefix,
    ) -> Outcome<Vec<Entry<Value>>> {
        self.list(user, &PrefixFilter::from(prefix)).await
    }
}
