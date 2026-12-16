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

//! Parameter repository.

use serde_json::Value;
use ymir_core::errors::Outcome;

use crate::entities::{EditParameterCommand, Entry, Key, NewParameterCommand, PrefixFilter};

/// The parameters of each user, kept with their value.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait::async_trait]
pub trait ParameterRepoTrait: Send + Sync {
    async fn get_all_parameters(&self, filter: &PrefixFilter) -> Outcome<Vec<Entry<Value>>>;
    async fn count_parameters(&self, filter: &PrefixFilter) -> Outcome<u64>;
    async fn get_batch_parameters(&self, user_id: &str, keys: &[Key])
    -> Outcome<Vec<Entry<Value>>>;
    async fn get_parameter_by_key(&self, user_id: &str, key: &Key)
    -> Outcome<Option<Entry<Value>>>;
    /// `KeystoreError::AlreadyExists` when the key is taken.
    async fn create_parameter(
        &self,
        user_id: &str,
        cmd: &NewParameterCommand<Value>,
    ) -> Outcome<Entry<Value>>;
    /// Only over `cmd.expected_version`; else `KeystoreError::VersionConflict` (or `NotFound`).
    async fn put_parameter(
        &self,
        user_id: &str,
        key: &Key,
        cmd: &EditParameterCommand<Value>,
        actor: &str,
    ) -> Outcome<Entry<Value>>;
    /// `KeystoreError::NotFound` when the key does not exist.
    async fn delete_parameter(&self, user_id: &str, key: &Key) -> Outcome<()>;
}
