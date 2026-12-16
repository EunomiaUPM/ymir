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

use ymir_core::errors::Outcome;
use async_trait::async_trait;

/// The CRUD of every repository: `M` is the stored row, `P` what a new one is made from.
#[async_trait]
pub trait CrudRepoTrait<M, P>: Send + Sync + 'static
where
    M: Send + Sync + 'static,
    P: Send + Sync + 'static,
{
    /// Up to `limit` rows from `offset`.
    async fn get_all(&self, limit: Option<u64>, offset: Option<u64>) -> Outcome<Vec<M>>;

    /// The row `id`; missing-resource error if none.
    async fn get_by_id(&self, id: &str) -> Outcome<M>;

    /// Creates a row from `plan`.
    async fn create(&self, plan: P) -> Outcome<M>;

    /// Writes every column of `model`.
    async fn update(&self, model: M) -> Outcome<M>;

    /// Deletes the row `id`.
    async fn delete(&self, id: &str) -> Outcome<()>;
}
