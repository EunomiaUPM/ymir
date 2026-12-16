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

//! Dead letter queue repository.

use async_trait::async_trait;
use ymir_oauth::OwnerScope;
use ymir_core::errors::Outcome;

use crate::entities::DeadLetterRecord;
use crate::entities::DeadLetterFilter;
use ymir_data::paginated_spec::{Page, Sort};


/// Persistence of deliveries that gave up, until they are replayed or purged.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait EventDeadLetterRepoTrait: Send + Sync + 'static {
    async fn create_dead_letter(&self, record: &DeadLetterRecord) -> Outcome<DeadLetterRecord>;
    async fn get_dead_letter(
        &self,
        scope: &OwnerScope,
        id: &str,
    ) -> Outcome<Option<DeadLetterRecord>>;
    /// Page of the dead letters in `scope`.
    async fn list_dead_letters(
        &self,
        scope: &OwnerScope,
        filter: &DeadLetterFilter,
        page: &Page,
        sort: &Sort,
    ) -> Outcome<(Vec<DeadLetterRecord>, u64)>;
    /// Marks the dead letter as replayed once a new delivery is queued.
    async fn mark_replayed(&self, id: &str) -> Outcome<()>;
    async fn delete_dead_letter(&self, scope: &OwnerScope, id: &str) -> Outcome<()>;
}
