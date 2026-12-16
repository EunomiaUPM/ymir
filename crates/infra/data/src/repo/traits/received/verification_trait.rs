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

use crate::repo::traits::CrudRepoTrait;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use ymir_core::errors::Outcome;
use ymir_oid4vc::entities::received_verification::{Model, Plan};

/// The presentations this participant asked for, as verifier.
#[async_trait]
pub trait RecvVerificationRepoTrait: CrudRepoTrait<Model, Plan> + Send + Sync + 'static {
    /// The verification the wallet answers with `state`.
    async fn get_by_state(&self, state: &str) -> Outcome<Model>;

    /// The latest verification of the grant.
    async fn get_latest_by_grant(&self, grant_id: &str) -> Outcome<Model>;

    /// Every verification of the grant, oldest first.
    async fn get_all_by_grant(&self, grant_id: &str) -> Outcome<Vec<Model>>;

    /// Marks as expired the verifications still pending that were created before `created_before`.
    async fn expire_stale_pending(
        &self,
        created_before: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Outcome<u64>;
}

#[cfg(feature = "mock")]
repo_mock!(
    RecvVerificationRepoTrait < Model,
    Plan > {
        async fn get_by_state(&self, state: &str) -> Outcome<Model>;
        async fn get_latest_by_grant(&self, grant_id: &str) -> Outcome<Model>;
        async fn get_all_by_grant(&self, grant_id: &str) -> Outcome<Vec<Model>>;
        async fn expire_stale_pending(
            &self,
            created_before: DateTime<Utc>,
            now: DateTime<Utc>,
        ) -> Outcome<u64>;
    }
);
