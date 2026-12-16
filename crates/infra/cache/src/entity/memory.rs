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

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use async_trait::async_trait;
use urn::Urn;
use ymir_core::errors::Outcome;

use super::{EntityCacheTrait, LookupCacheTrait, page_range};
use crate::TtlMap;

/// Members of a sorted set and their scores.
type Ranked = HashMap<Urn, f64>;

/// The cache in this process's memory: nothing to run, but each process has its own and loses it
/// on restart. Collections and relations keep ids; an id whose entry expired is dropped.
pub struct MemoryCache<D> {
    entries: TtlMap<Urn, D>,
    mains: TtlMap<String, Urn>,
    collection: Mutex<Ranked>,
    relations: Mutex<HashMap<(String, Urn), Ranked>>,
    max: usize,
}

impl<D: Clone + Send + Sync + 'static> MemoryCache<D> {
    /// Entries live `ttl`; at most `max` of them.
    pub fn new(ttl: Duration, max: usize) -> Self {
        Self {
            entries: TtlMap::new(ttl, max),
            mains: TtlMap::new(ttl, max),
            collection: Mutex::new(HashMap::new()),
            relations: Mutex::new(HashMap::new()),
            max,
        }
    }

    /// The page of `set`, highest score first, with the ids whose entry expired dropped.
    fn page(&self, set: &mut Ranked, limit: Option<u64>, page: Option<u64>) -> Vec<D> {
        set.retain(|id, _| self.entries.get(id).is_some());
        let mut ranked: Vec<(&Urn, &f64)> = set.iter().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(a.1));
        let ids = ranked.into_iter().map(|(id, _)| id);
        let ids: Vec<&Urn> = match page_range(limit, page) {
            Some((first, last)) => ids.skip(first).take(last + 1 - first).collect(),
            None => ids.collect(),
        };
        ids.into_iter()
            .filter_map(|id| self.entries.get(id))
            .collect()
    }

    /// Adds to `set`, first dropping the expired ids when it is full.
    fn rank(&self, set: &mut Ranked, id: &Urn, score: f64) {
        if set.len() >= self.max {
            set.retain(|id, _| self.entries.get(id).is_some());
        }
        set.insert(id.clone(), score);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[async_trait]
impl<D: Clone + Send + Sync + 'static> EntityCacheTrait<D> for MemoryCache<D> {
    async fn get_single(&self, id: &Urn) -> Outcome<Option<D>> {
        Ok(self.entries.get(id))
    }
    async fn set_single(&self, id: &Urn, model: &D) -> Outcome<()> {
        self.entries.insert(id.clone(), model.clone());
        Ok(())
    }
    async fn delete_single(&self, id: &Urn) -> Outcome<()> {
        self.entries.remove(id);
        Ok(())
    }
    async fn get_main(&self, key: &str) -> Outcome<Option<D>> {
        Ok(self.mains.get(key).and_then(|id| self.entries.get(&id)))
    }
    async fn set_main(&self, key: &str, id: &Urn, model: &D) -> Outcome<()> {
        self.entries.insert(id.clone(), model.clone());
        self.mains.insert(key.to_string(), id.clone());
        Ok(())
    }
    async fn delete_main(&self, key: &str) -> Outcome<()> {
        self.mains.remove(key);
        Ok(())
    }
    async fn get_collection(&self, limit: Option<u64>, page: Option<u64>) -> Outcome<Vec<D>> {
        Ok(self.page(&mut lock(&self.collection), limit, page))
    }
    async fn add_to_collection(&self, id: &Urn, score: f64) -> Outcome<()> {
        self.rank(&mut lock(&self.collection), id, score);
        Ok(())
    }
    async fn remove_from_collection(&self, id: &Urn) -> Outcome<()> {
        lock(&self.collection).remove(id);
        Ok(())
    }
    async fn get_batch(&self, ids: &[Urn]) -> Outcome<Vec<D>> {
        Ok(ids.iter().filter_map(|id| self.entries.get(id)).collect())
    }
}

#[async_trait]
impl<D: Clone + Send + Sync + 'static> LookupCacheTrait<D> for MemoryCache<D> {
    async fn get_by_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        limit: Option<u64>,
        page: Option<u64>,
    ) -> Outcome<Vec<D>> {
        let mut relations = lock(&self.relations);
        let key = (parent_name.to_string(), parent_id.clone());
        Ok(match relations.get_mut(&key) {
            Some(children) => self.page(children, limit, page),
            None => vec![],
        })
    }
    async fn add_to_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        child_id: &Urn,
        score: f64,
    ) -> Outcome<()> {
        let mut relations = lock(&self.relations);
        let children = relations
            .entry((parent_name.to_string(), parent_id.clone()))
            .or_default();
        self.rank(children, child_id, score);
        Ok(())
    }
    async fn remove_from_relation(
        &self,
        parent_name: &str,
        parent_id: &Urn,
        child_id: &Urn,
    ) -> Outcome<()> {
        let key = (parent_name.to_string(), parent_id.clone());
        if let Some(children) = lock(&self.relations).get_mut(&key) {
            children.remove(child_id);
        }
        Ok(())
    }
}
