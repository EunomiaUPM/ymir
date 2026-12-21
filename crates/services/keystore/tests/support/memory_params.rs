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

//! Parameters kept in memory, per user, with the store's version checks.

use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Utc;
use serde_json::Value;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::access::UserInfo;
use ymir_keystore::entities::{
    EditParameterCommand, Metadata, NewParameterCommand, PrefixFilter, Version,
};
use ymir_keystore::{Entry, EntryKind, Key, KeystoreErrors, ParameterStoreTrait};

/// A [`ParameterStoreTrait`] over a map: a repeated key or a stale version is a 409.
#[derive(Default)]
pub struct MemoryParameterStore {
    rows: Mutex<HashMap<(String, String), (Value, Version)>>,
}

impl MemoryParameterStore {
    fn entry(user_id: &str, key: Key, value: Value, version: Version) -> Entry<Value> {
        let now = Utc::now();
        Entry {
            metadata: Metadata {
                user_id: user_id.to_string(),
                key,
                version,
                created_at: now,
                updated_at: now,
                created_by: user_id.to_string(),
                updated_by: user_id.to_string(),
                deleted_at: None,
                description: None,
            },
            value,
        }
    }

    fn slot(user: &UserInfo, key: &Key) -> (String, String) {
        (user.id().to_string(), key.as_str().to_string())
    }
}

#[async_trait::async_trait]
impl ParameterStoreTrait for MemoryParameterStore {
    async fn create(
        &self,
        user: &UserInfo,
        cmd: &NewParameterCommand<Value>,
    ) -> Outcome<Entry<Value>> {
        let mut rows = self.rows.lock().unwrap();
        let slot = Self::slot(user, &cmd.key);
        if rows.contains_key(&slot) {
            return Err(Errors::entry_already_exists(EntryKind::Parameter, &cmd.key));
        }
        rows.insert(slot, (cmd.value.clone(), Version::INITIAL));
        Ok(Self::entry(
            user.id(),
            cmd.key.clone(),
            cmd.value.clone(),
            Version::INITIAL,
        ))
    }

    async fn read(&self, user: &UserInfo, key: &Key) -> Outcome<Entry<Value>> {
        let rows = self.rows.lock().unwrap();
        let (value, version) = rows
            .get(&Self::slot(user, key))
            .cloned()
            .ok_or_else(|| Errors::entry_not_found(EntryKind::Parameter, key))?;
        Ok(Self::entry(user.id(), key.clone(), value, version))
    }

    async fn update(
        &self,
        user: &UserInfo,
        key: &Key,
        cmd: &EditParameterCommand<Value>,
        _actor: &str,
    ) -> Outcome<Version> {
        let mut rows = self.rows.lock().unwrap();
        let slot = rows
            .get_mut(&Self::slot(user, key))
            .ok_or_else(|| Errors::entry_not_found(EntryKind::Parameter, key))?;
        if slot.1 != cmd.expected_version {
            return Err(Errors::entry_version_conflict(
                EntryKind::Parameter,
                key,
                cmd.expected_version,
                slot.1,
            ));
        }
        let next = slot.1.next();
        *slot = (cmd.value.clone(), next);
        Ok(next)
    }

    async fn delete(&self, user: &UserInfo, key: &Key) -> Outcome<()> {
        let mut rows = self.rows.lock().unwrap();
        rows.remove(&Self::slot(user, key))
            .ok_or_else(|| Errors::entry_not_found(EntryKind::Parameter, key))?;
        Ok(())
    }

    async fn list(&self, user: &UserInfo, filter: &PrefixFilter) -> Outcome<Vec<Entry<Value>>> {
        let prefix = filter.prefix.as_deref().unwrap_or("");
        let owner = filter.user_id.as_deref().unwrap_or(user.id());
        let rows = self.rows.lock().unwrap();
        Ok(rows
            .iter()
            .filter(|((u, k), _)| u == owner && k.starts_with(prefix))
            .map(|((u, k), (v, ver))| Self::entry(u, Key::new(k).unwrap(), v.clone(), *ver))
            .collect())
    }

    async fn batch(&self, user: &UserInfo, keys: &[Key]) -> Outcome<Vec<Entry<Value>>> {
        let rows = self.rows.lock().unwrap();
        Ok(keys
            .iter()
            .filter_map(|k| {
                rows.get(&Self::slot(user, k))
                    .map(|(v, ver)| Self::entry(user.id(), k.clone(), v.clone(), *ver))
            })
            .collect())
    }
}
