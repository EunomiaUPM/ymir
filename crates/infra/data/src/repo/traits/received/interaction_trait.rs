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

use async_trait::async_trait;

use crate::repo::traits::CrudRepoTrait;
use ymir_core::errors::Outcome;
use ymir_gnap::entities::received_interaction::{Model, Plan};

/// The interactions of the grants this participant received, as AS.
#[async_trait]
pub trait RecvInteractionRepoTrait: CrudRepoTrait<Model, Plan> + Send + Sync {
    /// The interaction a client continues with `continuation_id`.
    async fn get_by_continuation_id(&self, continuation_id: &str) -> Outcome<Model>;

    /// The latest interaction of the grant.
    async fn get_latest_by_grant(&self, grant_id: &str) -> Outcome<Model>;
}

#[cfg(feature = "mock")]
repo_mock!(
    RecvInteractionRepoTrait < Model,
    Plan > {
        async fn get_by_continuation_id(&self, continuation_id: &str) -> Outcome<Model>;
        async fn get_latest_by_grant(&self, grant_id: &str) -> Outcome<Model>;
    }
);
