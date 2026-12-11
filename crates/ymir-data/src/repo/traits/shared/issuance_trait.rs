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

use crate::entities::shared::issuance::{Model, Plan};
use ymir_core::errors::Outcome;
use crate::repo::traits::CrudRepoTrait;
use async_trait::async_trait;

/// The credentials this participant issues (OpenID4VCI 1.0).
#[async_trait]
pub trait IssuanceRepoTrait: CrudRepoTrait<Model, Plan> + Send + Sync + 'static {
    /// The issuance of the pre-authorized `code`; missing-resource error if none.
    async fn get_by_pre_auth_code(&self, code: &str) -> Outcome<Model>;

    /// The issuance of the access `token`, at the Credential Endpoint.
    async fn get_by_token(&self, token: &str) -> Outcome<Model>;
}

#[cfg(feature = "mock")]
mockall::mock! {
    pub IssuanceRepoTrait {}

    #[async_trait]
    impl CrudRepoTrait<Model, Plan> for IssuanceRepoTrait {
        async fn get_all(&self, limit: Option<u64>, offset: Option<u64>) -> Outcome<Vec<Model>>;
        async fn get_by_id(&self, id: &str) -> Outcome<Model>;
        async fn create(&self, plan: Plan) -> Outcome<Model>;
        async fn update(&self, model: Model) -> Outcome<Model>;
        async fn delete(&self, id: &str) -> Outcome<()>;
    }

    #[async_trait]
    impl IssuanceRepoTrait for IssuanceRepoTrait {
        async fn get_by_pre_auth_code(&self, code: &str) -> Outcome<Model>;
        async fn get_by_token(&self, token: &str) -> Outcome<Model>;
    }
}
