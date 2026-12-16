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

use std::marker::PhantomData;

use async_trait::async_trait;
use urn::Urn;
use ymir_core::errors::Outcome;

use super::{EntityCacheTrait, LookupCacheTrait};

/// Stores nothing and always misses, for agents without a cache.
pub struct NoopCache<D>(PhantomData<fn() -> D>);

impl<D> NoopCache<D> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<D> Default for NoopCache<D> {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl<D: Send + Sync + 'static> EntityCacheTrait<D> for NoopCache<D> {
    async fn get_single(&self, _id: &Urn) -> Outcome<Option<D>> {
        Ok(None)
    }
    async fn set_single(&self, _id: &Urn, _model: &D) -> Outcome<()> {
        Ok(())
    }
    async fn delete_single(&self, _id: &Urn) -> Outcome<()> {
        Ok(())
    }
    async fn get_main(&self, _key: &str) -> Outcome<Option<D>> {
        Ok(None)
    }
    async fn set_main(&self, _key: &str, _id: &Urn, _model: &D) -> Outcome<()> {
        Ok(())
    }
    async fn delete_main(&self, _key: &str) -> Outcome<()> {
        Ok(())
    }
    async fn get_collection(&self, _limit: Option<u64>, _page: Option<u64>) -> Outcome<Vec<D>> {
        Ok(vec![])
    }
    async fn add_to_collection(&self, _id: &Urn, _score: f64) -> Outcome<()> {
        Ok(())
    }
    async fn remove_from_collection(&self, _id: &Urn) -> Outcome<()> {
        Ok(())
    }
    async fn get_batch(&self, _ids: &[Urn]) -> Outcome<Vec<D>> {
        Ok(vec![])
    }
}

#[async_trait]
impl<D: Send + Sync + 'static> LookupCacheTrait<D> for NoopCache<D> {
    async fn get_by_relation(
        &self,
        _parent_name: &str,
        _parent_id: &Urn,
        _limit: Option<u64>,
        _page: Option<u64>,
    ) -> Outcome<Vec<D>> {
        Ok(vec![])
    }
    async fn add_to_relation(
        &self,
        _parent_name: &str,
        _parent_id: &Urn,
        _child_id: &Urn,
        _score: f64,
    ) -> Outcome<()> {
        Ok(())
    }
    async fn remove_from_relation(
        &self,
        _parent_name: &str,
        _parent_id: &Urn,
        _child_id: &Urn,
    ) -> Outcome<()> {
        Ok(())
    }
}
