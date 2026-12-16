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

//! Secret repository: the secrets with their values.

use ymir_core::errors::Outcome;

use crate::entities::{
    EditSecretCommand, Key, Metadata, NewSecretCommand, PrefixFilter, SecretEntry,
};

/// The secrets of each user, with their values ([`VaultSecretRepo`](crate::data::repo::VaultSecretRepo)).
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait::async_trait]
pub trait SecretRepoTrait: Send + Sync {
    /// Listings carry no values.
    async fn get_all_secrets(&self, filter: &PrefixFilter) -> Outcome<Vec<Metadata>>;
    async fn count_secrets(&self, filter: &PrefixFilter) -> Outcome<u64>;
    async fn get_batch_secrets(&self, user_id: &str, keys: &[Key]) -> Outcome<Vec<SecretEntry>>;
    async fn get_secret_by_key(&self, user_id: &str, key: &Key) -> Outcome<Option<SecretEntry>>;
    /// `KeystoreError::AlreadyExists` when the key is taken.
    async fn create_secret(&self, user_id: &str, cmd: &NewSecretCommand) -> Outcome<SecretEntry>;
    /// Only over `cmd.expected_version`; else `KeystoreError::VersionConflict` (or `NotFound`).
    async fn put_secret(
        &self,
        user_id: &str,
        key: &Key,
        cmd: &EditSecretCommand,
    ) -> Outcome<SecretEntry>;
    /// `KeystoreError::NotFound` when the key does not exist.
    async fn delete_secret(&self, user_id: &str, key: &Key) -> Outcome<()>;
}
