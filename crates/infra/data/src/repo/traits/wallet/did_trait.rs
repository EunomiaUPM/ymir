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
use ymir_core::errors::Outcome;
use ymir_crypto::entities::did::Model;

/// The wallet's DIDs.
#[async_trait]
pub trait DidRepoTrait: CrudRepoTrait<Model, Model> + Send + Sync + 'static {
    /// The DID `did`; missing-resource error if none.
    async fn get_by_did(&self, did: &str) -> Outcome<Model>;

    /// The default DID, used when no other is asked for.
    async fn get_default(&self) -> Outcome<Model>;

    /// Makes `id` the default DID, and the previous one no longer.
    async fn set_default_id(&self, id: &str) -> Outcome<Model>;
    async fn set_default_by_did(&self, did: &str) -> Outcome<Model>;
    async fn delete_by_did(&self, did: &str) -> Outcome<()>;
}

#[cfg(feature = "mock")]
repo_mock!(
    DidRepoTrait < Model,
    Model > {
        async fn get_by_did(&self, did: &str) -> Outcome<Model>;
        async fn get_default(&self) -> Outcome<Model>;
        async fn set_default_id(&self, id: &str) -> Outcome<Model>;
        async fn set_default_by_did(&self, did: &str) -> Outcome<Model>;
        async fn delete_by_did(&self, did: &str) -> Outcome<()>;
    }
);
