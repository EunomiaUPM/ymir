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
use std::time::Duration;

use async_trait::async_trait;
use redis::aio::MultiplexedConnection;
use serde::Serialize;
use serde::de::DeserializeOwned;
use urn::Urn;
use ymir_core::errors::{Errors, Outcome};

use super::{CacheErrors, EntityCacheTrait, LookupCacheTrait, page_range};

/// The cache in Redis, shared by every replica; entities are RedisJSON documents, so Redis needs
/// the JSON module. Keys: `<namespace>:<entity>:<urn>`, `<namespace>:<entity>:main:<key>`,
/// `<namespace>:<entity>:all` and `<namespace>:<entity>:<parent>:<parent urn>`.
pub struct RedisCache<D> {
    conn: MultiplexedConnection,
    namespace: String,
    entity: String,
    ttl: Duration,
    _entity: PhantomData<fn() -> D>,
}

impl<D> RedisCache<D> {
    /// `namespace` scopes the keys (`ds_agent_dataplane`), `entity` names them (`transfers`).
    pub fn new(conn: MultiplexedConnection, namespace: &str, entity: &str, ttl: Duration) -> Self {
        Self {
            conn,
            namespace: namespace.to_string(),
            entity: entity.to_string(),
            ttl,
            _entity: PhantomData,
        }
    }

    /// Opens a connection to `url` (`redis://user:password@host:port`).
    pub async fn connect(url: &str, namespace: &str, entity: &str, ttl: Duration) -> Outcome<Self> {
        let client = redis::Client::open(url).map_err(failed)?;
        let conn = client
            .get_multiplexed_async_connection()
            .await
            .map_err(failed)?;
        Ok(Self::new(conn, namespace, entity, ttl))
    }

    fn key(&self, id: &Urn) -> String {
        format!("{}:{}:{}", self.namespace, self.entity, id)
    }

    fn main_key(&self, key: &str) -> String {
        format!("{}:{}:main:{}", self.namespace, self.entity, key)
    }

    fn all_key(&self) -> String {
        format!("{}:{}:all", self.namespace, self.entity)
    }

    fn relation_key(&self, parent: &str, parent_id: &Urn) -> String {
        format!(
            "{}:{}:{}:{}",
            self.namespace, self.entity, parent, parent_id
        )
    }

    fn conn(&self) -> MultiplexedConnection {
        self.conn.clone()
    }
}

fn failed(e: redis::RedisError) -> Errors {
    Errors::cache("Redis cache operation failed").with_source(e)
}

/// `ZREVRANGE` bounds of a page; the whole set without limit and page.
fn bounds(limit: Option<u64>, page: Option<u64>) -> (isize, isize) {
    page_range(limit, page).map_or((0, -1), |(first, last)| (first as isize, last as isize))
}

impl<D: DeserializeOwned> RedisCache<D> {
    async fn one(&self, key: String) -> Outcome<Option<D>> {
        let json: Option<String> = redis::cmd("JSON.GET")
            .arg(key)
            .arg("$")
            .query_async(&mut self.conn())
            .await
            .map_err(failed)?;
        match json {
            Some(json) => Ok(serde_json::from_str::<Vec<D>>(&json)?.pop()),
            None => Ok(None),
        }
    }

    async fn many(&self, keys: Vec<String>) -> Outcome<Vec<D>> {
        if keys.is_empty() {
            return Ok(vec![]);
        }
        let found: Vec<Option<String>> = redis::cmd("JSON.MGET")
            .arg(&keys)
            .arg("$")
            .query_async(&mut self.conn())
            .await
            .map_err(failed)?;
        let mut entities = Vec::with_capacity(found.len());
        for json in found.into_iter().flatten() {
            entities.extend(serde_json::from_str::<Vec<D>>(&json)?.pop());
        }
        Ok(entities)
    }

    async fn range(&self, set: String, limit: Option<u64>, page: Option<u64>) -> Outcome<Vec<D>> {
        let (start, stop) = bounds(limit, page);
        let keys: Vec<String> = redis::cmd("ZREVRANGE")
            .arg(set)
            .arg(start)
            .arg(stop)
            .query_async(&mut self.conn())
            .await
            .map_err(failed)?;
        self.many(keys).await
    }
}

#[async_trait]
impl<D> EntityCacheTrait<D> for RedisCache<D>
where
    D: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    async fn get_single(&self, id: &Urn) -> Outcome<Option<D>> {
        self.one(self.key(id)).await
    }

    async fn set_single(&self, id: &Urn, model: &D) -> Outcome<()> {
        let key = self.key(id);
        redis::pipe()
            .atomic()
            .cmd("JSON.SET")
            .arg(&key)
            .arg("$")
            .arg(serde_json::to_string(model)?)
            .cmd("EXPIRE")
            .arg(&key)
            .arg(self.ttl.as_secs())
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }

    async fn delete_single(&self, id: &Urn) -> Outcome<()> {
        redis::cmd("DEL")
            .arg(self.key(id))
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }

    async fn get_main(&self, key: &str) -> Outcome<Option<D>> {
        let target: Option<String> = redis::cmd("GET")
            .arg(self.main_key(key))
            .query_async(&mut self.conn())
            .await
            .map_err(failed)?;
        match target {
            Some(target) => self.one(target).await,
            None => Ok(None),
        }
    }

    async fn set_main(&self, key: &str, id: &Urn, model: &D) -> Outcome<()> {
        self.set_single(id, model).await?;
        let main_key = self.main_key(key);
        redis::pipe()
            .atomic()
            .cmd("SET")
            .arg(&main_key)
            .arg(self.key(id))
            .cmd("EXPIRE")
            .arg(&main_key)
            .arg(self.ttl.as_secs())
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }

    async fn delete_main(&self, key: &str) -> Outcome<()> {
        redis::cmd("DEL")
            .arg(self.main_key(key))
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }

    async fn get_collection(&self, limit: Option<u64>, page: Option<u64>) -> Outcome<Vec<D>> {
        self.range(self.all_key(), limit, page).await
    }

    async fn add_to_collection(&self, id: &Urn, score: f64) -> Outcome<()> {
        redis::cmd("ZADD")
            .arg(self.all_key())
            .arg(score)
            .arg(self.key(id))
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }

    async fn remove_from_collection(&self, id: &Urn) -> Outcome<()> {
        redis::cmd("ZREM")
            .arg(self.all_key())
            .arg(self.key(id))
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }

    async fn get_batch(&self, ids: &[Urn]) -> Outcome<Vec<D>> {
        self.many(ids.iter().map(|id| self.key(id)).collect()).await
    }
}

#[async_trait]
impl<D> LookupCacheTrait<D> for RedisCache<D>
where
    D: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    async fn get_by_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        limit: Option<u64>,
        page: Option<u64>,
    ) -> Outcome<Vec<D>> {
        self.range(self.relation_key(parent_name, parent_id), limit, page)
            .await
    }

    async fn add_to_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        child_id: &Urn,
        score: f64,
    ) -> Outcome<()> {
        redis::cmd("ZADD")
            .arg(self.relation_key(parent_name, parent_id))
            .arg(score)
            .arg(self.key(child_id))
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }

    async fn remove_from_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        child_id: &Urn,
    ) -> Outcome<()> {
        redis::cmd("ZREM")
            .arg(self.relation_key(parent_name, parent_id))
            .arg(self.key(child_id))
            .query_async::<()>(&mut self.conn())
            .await
            .map_err(failed)
    }
}
