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

use crate::entities::sent::grant::{Model, Plan};
use ymir_core::errors::Outcome;
use crate::repo::traits::CrudRepoTrait;
use crate::{GrantSort, ListPage, Listed, SentGrantListFilter, VcRequestListFilter};
use async_trait::async_trait;
use chrono::{DateTime, Utc};

/// The grants this participant asked peers for, as client.
#[async_trait]
pub trait SentGrantRepoTrait: CrudRepoTrait<Model, Plan> + Send + Sync + 'static {
    /// One page of the access-token grants `filter.tenant` sees, paged in the database.
    async fn find_page(
        &self,
        filter: &SentGrantListFilter,
        page: &ListPage<GrantSort>,
    ) -> Outcome<Listed<Model>>;

    /// Lists one page of VC requests, whoever made them, filtered and paged in the database.
    async fn find_vc_requests_page(
        &self,
        filter: &VcRequestListFilter,
        page: &ListPage<GrantSort>,
    ) -> Outcome<Listed<Model>>;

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
mockall::mock! {
    pub SentGrantRepoTrait {}

    #[async_trait]
    impl CrudRepoTrait<Model, Plan> for SentGrantRepoTrait {
        async fn get_all(&self, limit: Option<u64>, offset: Option<u64>) -> Outcome<Vec<Model>>;
        async fn get_by_id(&self, id: &str) -> Outcome<Model>;
        async fn create(&self, plan: Plan) -> Outcome<Model>;
        async fn update(&self, model: Model) -> Outcome<Model>;
        async fn delete(&self, id: &str) -> Outcome<()>;
    }

    #[async_trait]
    impl SentGrantRepoTrait for SentGrantRepoTrait {
        async fn find_page(&self, filter: &SentGrantListFilter, page: &ListPage<GrantSort>) -> Outcome<Listed<Model>>;
        async fn find_vc_requests_page(&self, filter: &VcRequestListFilter, page: &ListPage<GrantSort>) -> Outcome<Listed<Model>>;
        async fn get_active_access(&self, user_id: &str, participant_id: &str) -> Outcome<Option<Model>>;
        async fn has_open_access(&self, user_id: &str, participant_id: &str, processing_since: DateTime<Utc>) -> Outcome<bool>;
        async fn finalize_expired(&self, now: DateTime<Utc>) -> Outcome<u64>;
        async fn finalize_stale_pending(&self, created_before: DateTime<Utc>, now: DateTime<Utc>) -> Outcome<u64>;
    }
}
