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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use super::RecvGrantListFilter;
use crate::repo::traits::{CrudRepoTrait, PagedRepoTrait};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use ymir_core::errors::Outcome;
use ymir_gnap::entities::received_grant::{FinalRotation, Model, Plan};

/// The grants this participant received, as AS.
#[async_trait]
pub trait RecvGrantRepoTrait:
    CrudRepoTrait<Model, Plan>
    + PagedRepoTrait<Filter = RecvGrantListFilter, Item = Model>
    + Send
    + Sync
    + 'static
{
    /// The approved access-token grant whose unexpired final token hashes to `hash`.
    async fn get_valid_by_final_hash(&self, hash: &str, now: DateTime<Utc>) -> Outcome<Model>;

    async fn get_by_managing_id(&self, managing_id: &str) -> Outcome<Model>;

    async fn rotate_final(
        &self,
        id: &str,
        expected_managing_hash: &str,
        rotation: FinalRotation,
    ) -> Outcome<bool>;

    async fn finalize_expired(&self, now: DateTime<Utc>) -> Outcome<u64>;

    /// Finalizes the `Pending` access grants created before `created_before`; how many.
    async fn finalize_stale_pending(
        &self,
        created_before: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Outcome<u64>;
}

#[cfg(feature = "mock")]
repo_mock!(RecvGrantRepoTrait<Model, Plan> paged by RecvGrantListFilter; {
    async fn get_valid_by_final_hash(&self, hash: &str, now: DateTime<Utc>) -> Outcome<Model>;
    async fn get_by_managing_id(&self, managing_id: &str) -> Outcome<Model>;
    async fn rotate_final(&self, id: &str, expected_managing_hash: &str, rotation: FinalRotation) -> Outcome<bool>;
    async fn finalize_expired(&self, now: DateTime<Utc>) -> Outcome<u64>;
    async fn finalize_stale_pending(&self, created_before: DateTime<Utc>, now: DateTime<Utc>) -> Outcome<u64>;
});
