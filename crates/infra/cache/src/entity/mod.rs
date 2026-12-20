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

//! Cache of one entity type: single entries, a "main" one per key, a sorted collection and the
//! children of a parent, in memory ([`MemoryCache`]), Redis ([`RedisCache`], feature `redis`) or
//! nowhere ([`NoopCache`]); [`CacheConfig`] picks one. The database stays the source of truth:
//! services write through after a successful write and ignore cache failures. Entries are not
//! scoped by owner, so what is read still goes through the service's scope checks.
//!
//! [`RedisCache`]: crate::entity::RedisCache

mod config;
mod errors;
mod memory;
mod noop;
#[cfg(feature = "redis")]
mod redis;
mod secrets;

pub use config::{CacheBackend, CacheConfig};
pub use errors::{CacheError, CacheErrors};
pub use memory::MemoryCache;
pub use noop::NoopCache;
#[cfg(feature = "redis")]
pub use redis::RedisCache;
pub use secrets::{CACHE_CREDENTIALS, CacheSecrets};

use async_trait::async_trait;
use urn::Urn;
use ymir_core::errors::Outcome;

/// Cache of one entity type: single entries, main entries by key and a sorted collection.
#[async_trait]
pub trait EntityCacheTrait<D>: LookupCacheTrait<D> + Send + Sync {
    /// `None` when the entity is not cached.
    async fn get_single(&self, id: &Urn) -> Outcome<Option<D>>;
    /// Stores the entity with the cache's lifetime.
    async fn set_single(&self, id: &Urn, model: &D) -> Outcome<()>;
    /// Removes the entity; the collection and relations are left untouched.
    async fn delete_single(&self, id: &Urn) -> Outcome<()>;
    /// The main entity under `key` (the catalog keeps one per connector).
    async fn get_main(&self, key: &str) -> Outcome<Option<D>>;
    /// Stores the entity and points the main `key` at it.
    async fn set_main(&self, key: &str, id: &Urn, model: &D) -> Outcome<()>;
    /// Removes the main `key`; the entity it pointed at is left untouched.
    async fn delete_main(&self, key: &str) -> Outcome<()>;
    /// Page of the collection, highest score first; no limit and no page return everything.
    async fn get_collection(&self, limit: Option<u64>, page: Option<u64>) -> Outcome<Vec<D>>;
    /// Adds the entity to the collection; `score` sets its order.
    async fn add_to_collection(&self, id: &Urn, score: f64) -> Outcome<()>;
    async fn remove_from_collection(&self, id: &Urn) -> Outcome<()>;
    /// Entities found for `ids`; missing ones are left out.
    async fn get_batch(&self, ids: &[Urn]) -> Outcome<Vec<D>>;
}

/// Index from a parent entity to its children, highest score first.
#[async_trait]
pub trait LookupCacheTrait<D>: Send + Sync {
    async fn get_by_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        limit: Option<u64>,
        page: Option<u64>,
    ) -> Outcome<Vec<D>>;
    /// Links the child to the parent; `score` sets its order.
    async fn add_to_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        child_id: &Urn,
        score: f64,
    ) -> Outcome<()>;
    async fn remove_from_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        child_id: &Urn,
    ) -> Outcome<()>;
}

/// First and last index (inclusive) of a 1-based page; no limit and no page mean all of it.
fn page_range(limit: Option<u64>, page: Option<u64>) -> Option<(usize, usize)> {
    if limit.is_none() && page.is_none() {
        return None;
    }
    let limit = limit.unwrap_or(25) as usize;
    let start = (page.unwrap_or(1).max(1) as usize - 1) * limit;
    Some((start, start + limit - 1))
}
