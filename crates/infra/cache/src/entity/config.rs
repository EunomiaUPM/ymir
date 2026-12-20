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

use std::sync::Arc;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use ymir_core::errors::Outcome;

#[cfg(feature = "redis")]
use super::RedisCache;
use super::{CacheSecrets, EntityCacheTrait, MemoryCache, NoopCache};
#[cfg(not(feature = "redis"))]
use {super::CacheErrors, ymir_core::errors::Errors};

/// Where the entity caches live.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CacheBackend {
    /// No cache: every read goes to the database.
    None,
    /// In this process's memory: nothing to run, not shared between replicas.
    #[default]
    Memory,
    /// In Redis (with the JSON module), shared by every replica; needs the `redis` feature.
    Redis,
}

/// The `cache` block of an agent's config.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct CacheConfig {
    pub backend: CacheBackend,
    /// Seconds an entity stays cached.
    pub ttl_secs: u64,
    /// Most entities kept in memory per cache.
    pub max_entries: usize,
    /// With `redis`: its server; the user and password are in the vault
    /// ([`CACHE_CREDENTIALS`](super::CACHE_CREDENTIALS)).
    pub host: String,
    pub port: u16,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            backend: CacheBackend::Memory,
            ttl_secs: 86_400,
            max_entries: 10_000,
            host: "localhost".to_string(),
            port: 6379,
        }
    }
}

impl CacheConfig {
    /// The Redis URL, with `secrets` percent-encoded if there are any.
    pub fn redis_url(&self, secrets: Option<&CacheSecrets>) -> String {
        match secrets {
            Some(secrets) => format!(
                "redis://{}:{}@{}:{}",
                urlencoding::encode(&secrets.user),
                urlencoding::encode(&secrets.password),
                self.host,
                self.port,
            ),
            None => format!("redis://{}:{}", self.host, self.port),
        }
    }

    /// The cache of one entity type: `namespace` scopes its keys (`ds_agent_dataplane`),
    /// `entity` names them (`transfers`); `secrets`, those of Redis.
    pub async fn build<D>(
        &self,
        namespace: &str,
        entity: &str,
        secrets: Option<&CacheSecrets>,
    ) -> Outcome<Arc<dyn EntityCacheTrait<D>>>
    where
        D: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
    {
        let ttl = Duration::from_secs(self.ttl_secs);
        Ok(match self.backend {
            CacheBackend::None => Arc::new(NoopCache::new()),
            CacheBackend::Memory => Arc::new(MemoryCache::new(ttl, self.max_entries)),
            CacheBackend::Redis => {
                Self::redis(&self.redis_url(secrets), namespace, entity, ttl).await?
            }
        })
    }

    #[cfg(feature = "redis")]
    async fn redis<D>(
        url: &str,
        namespace: &str,
        entity: &str,
        ttl: Duration,
    ) -> Outcome<Arc<dyn EntityCacheTrait<D>>>
    where
        D: Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        Ok(Arc::new(
            RedisCache::connect(url, namespace, entity, ttl).await?,
        ))
    }

    #[cfg(not(feature = "redis"))]
    async fn redis<D>(
        _url: &str,
        _namespace: &str,
        _entity: &str,
        _ttl: Duration,
    ) -> Outcome<Arc<dyn EntityCacheTrait<D>>> {
        Err(Errors::cache(
            "cache backend `redis` needs the `redis` feature of ymir-cache",
        ))
    }
}
