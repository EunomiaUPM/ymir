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

//! Transactional event sink writing undispatched rows inside a caller [`UnitOfWork`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use ymir_config::types::EventNodeIdentity;
use ymir_core::errors::Outcome;

use crate::data::repo::EventStoreRepo;
use crate::entities::envelope::EventEnvelope;
use crate::services::event_sink::EventSinkTrait;

/// Persists envelopes with `dispatched_at = NULL` inside an active SQL transaction.
pub struct OutboxSink {
    event_repo: Arc<dyn EventStoreRepo>,
    node_identity: Option<Arc<EventNodeIdentity>>,
    emitted: Arc<AtomicBool>,
}

impl OutboxSink {
    /// Creates an outbox sink bound to a transaction-scoped repository and commit flag.
    pub fn new(
        event_repo: Arc<dyn EventStoreRepo>,
        node_identity: Option<Arc<EventNodeIdentity>>,
        emitted: Arc<AtomicBool>,
    ) -> Self {
        Self {
            event_repo,
            node_identity,
            emitted,
        }
    }
}

#[async_trait]
impl EventSinkTrait for OutboxSink {
    async fn emit_envelope(&self, mut envelope: EventEnvelope) -> Outcome<()> {
        if let Some(identity) = &self.node_identity {
            envelope.apply_node_identity(&identity.snapshot());
        }
        self.event_repo.insert_event(&envelope).await?;
        self.emitted.store(true, Ordering::Release);
        Ok(())
    }

    async fn emit_envelopes(&self, mut envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        if envelopes.is_empty() {
            return Ok(());
        }
        if let Some(identity) = &self.node_identity {
            let snapshot = identity.snapshot();
            for envelope in &mut envelopes {
                envelope.apply_node_identity(&snapshot);
            }
        }
        self.event_repo.insert_events_batch(&envelopes).await?;
        self.emitted.store(true, Ordering::Release);
        Ok(())
    }
}
