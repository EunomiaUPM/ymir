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

use super::SentGrantListFilter;
use crate::repo::traits::{CrudRepoTrait, PagedRepoTrait};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use ymir_core::errors::Outcome;
use ymir_gnap::entities::sent_grant::{Model, Plan};

/// The grants this participant asked peers for, as client.
#[async_trait]
pub trait SentGrantRepoTrait:
    CrudRepoTrait<Model, Plan>
    + PagedRepoTrait<Filter = SentGrantListFilter, Item = Model>
    + Send
    + Sync
    + 'static
{
    /// `user_id`'s latest approved access-token grant with `participant_id`, expired or not.
    async fn get_active_access(
        &self,
        user_id: &str,
        participant_id: &str,
    ) -> Outcome<Option<Model>>;

    async fn has_open_access(
        &self,
        user_id: &str,
        participant_id: &str,
        processing_since: DateTime<Utc>,
    ) -> Outcome<bool>;

    async fn finalize_expired(&self, now: DateTime<Utc>) -> Outcome<u64>;

    /// Finalizes the open access grants created before `created_before`; how many.
    async fn finalize_stale_pending(
        &self,
        created_before: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Outcome<u64>;
}

#[cfg(feature = "mock")]
repo_mock!(SentGrantRepoTrait<Model, Plan> paged by SentGrantListFilter; {
    async fn get_active_access(&self, user_id: &str, participant_id: &str) -> Outcome<Option<Model>>;
    async fn has_open_access(&self, user_id: &str, participant_id: &str, processing_since: DateTime<Utc>) -> Outcome<bool>;
    async fn finalize_expired(&self, now: DateTime<Utc>) -> Outcome<u64>;
    async fn finalize_stale_pending(&self, created_before: DateTime<Utc>, now: DateTime<Utc>) -> Outcome<u64>;
});
