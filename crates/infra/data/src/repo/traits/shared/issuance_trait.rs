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
use ymir_oid4vc::entities::issuance::{Model, Plan};

/// The credentials this participant issues (OpenID4VCI 1.0).
#[async_trait]
pub trait IssuanceRepoTrait: CrudRepoTrait<Model, Plan> + Send + Sync + 'static {
    /// The issuance of the pre-authorized `code`; missing-resource error if none.
    async fn get_by_pre_auth_code(&self, code: &str) -> Outcome<Model>;

    /// The issuance of the access `token`, at the Credential Endpoint.
    async fn get_by_token(&self, token: &str) -> Outcome<Model>;

    /// Spends the code of the issuance `id`, whose token counts from `now`; `false` if it was
    /// already spent. Of two at once, only one spends it.
    async fn spend_code(&self, id: &str, now: DateTime<Utc>) -> Outcome<bool>;
}

#[cfg(feature = "mock")]
repo_mock!(
    IssuanceRepoTrait < Model,
    Plan > {
        async fn get_by_pre_auth_code(&self, code: &str) -> Outcome<Model>;
        async fn get_by_token(&self, token: &str) -> Outcome<Model>;
        async fn spend_code(&self, id: &str, now: DateTime<Utc>) -> Outcome<bool>;
    }
);
