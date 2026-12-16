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

//! Event store repository port and UI read-state projection wrapper.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use urn::Urn;
use ymir_core::errors::Outcome;
use ymir_data::paginated_spec::{Page, Sort};
use ymir_oauth::OwnerScope;

use crate::entities::EventEnvelope;
use crate::entities::EventFilter;

/// Stored immutable event combined with the caller's personal `read_at` projection.
#[derive(Debug, Clone)]
pub struct StoredEvent {
    pub envelope: EventEnvelope,
    pub read_at: Option<DateTime<Utc>>,
}

impl StoredEvent {
    /// Wraps an unread envelope.
    pub fn unread(envelope: EventEnvelope) -> Self {
        Self {
            envelope,
            read_at: None,
        }
    }
}

/// Append-only store of canonical v2 events with separated reader state.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait EventStoreRepoTrait: Send + Sync + 'static {
    async fn insert_event(&self, event: &EventEnvelope) -> Outcome<()>;

    /// Stores a batch of envelopes; default falls back to sequential inserts.
    async fn insert_events_batch(&self, events: &[EventEnvelope]) -> Outcome<()> {
        for event in events {
            self.insert_event(event).await?;
        }
        Ok(())
    }

    async fn get_event_by_id(
        &self,
        scope: &OwnerScope,
        id: &Urn,
        reader_id: Option<String>,
    ) -> Outcome<Option<StoredEvent>>;

    /// A page of events plus the total count of the filtered set.
    async fn list_events(
        &self,
        scope: &OwnerScope,
        filter: &EventFilter,
        reader_id: Option<String>,
        page: &Page,
        sort: &Sort,
    ) -> Outcome<(Vec<StoredEvent>, u64)>;

    async fn count_unread(&self, scope: &OwnerScope, reader_id: Option<String>) -> Outcome<u64>;

    /// Marks one event read, or every unread one in scope when `id` is `None`; returns how many.
    async fn mark_read(
        &self,
        scope: &OwnerScope,
        reader_id: Option<String>,
        id: Option<Urn>,
    ) -> Outcome<u64>;

    /// Up to `limit` events not yet dispatched, oldest first, locked for this transaction.
    async fn claim_pending(&self, limit: u64) -> Outcome<Vec<EventEnvelope>>;

    /// Marks the events `ids` as dispatched at `dispatched_at`.
    async fn mark_dispatched(&self, ids: &[String], dispatched_at: DateTime<Utc>) -> Outcome<()>;
}
