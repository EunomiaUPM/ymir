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

//! What the database keeps of each secret: everything but its value, which is in the vault.

use ymir_core::errors::Outcome;

use crate::entities::{Key, Metadata, PrefixFilter, Version};

/// The metadata of the secrets of each user.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait::async_trait]
pub trait SecretMetadataRepoTrait: Send + Sync {
    async fn get_all(&self, filter: &PrefixFilter) -> Outcome<Vec<Metadata>>;
    async fn count(&self, filter: &PrefixFilter) -> Outcome<u64>;
    async fn get_batch(&self, user_id: &str, keys: &[Key]) -> Outcome<Vec<Metadata>>;
    async fn get_by_key(&self, user_id: &str, key: &Key) -> Outcome<Option<Metadata>>;
    /// `KeystoreError::AlreadyExists` when the key is taken.
    async fn create(
        &self,
        user_id: &str,
        key: &Key,
        description: Option<String>,
    ) -> Outcome<Metadata>;
    /// Bumps the version, only over `expected`; else `KeystoreError::VersionConflict` (or `NotFound`).
    async fn update(
        &self,
        user_id: &str,
        key: &Key,
        expected: Version,
        description: Option<String>,
    ) -> Outcome<Metadata>;
    /// `KeystoreError::NotFound` when the key does not exist.
    async fn delete(&self, user_id: &str, key: &Key) -> Outcome<()>;
}
