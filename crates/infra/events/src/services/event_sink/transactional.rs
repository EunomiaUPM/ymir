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

//! The sink that stores events inside the caller's transaction, for the pending-events worker.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use tokio::sync::Notify;
use ymir_core::errors::Outcome;
use ymir_data::repo::sea_orm::UnitOfWork;

use crate::config::EventNodeIdentity;
use crate::data::repo::traits::EventStoreRepoTrait;
use crate::entities::EventEnvelope;
use crate::services::event_sink::EventSinkTrait;

/// Stores envelopes as pending in a unit of work and wakes the pending-events worker on commit.
pub struct TransactionalEventSink {
    event_repo: Arc<dyn EventStoreRepoTrait>,
    node_identity: Option<Arc<EventNodeIdentity>>,
    stored: Arc<AtomicBool>,
}

impl TransactionalEventSink {
    /// The sink storing through `event_repo` (bound to `uow`); `worker` is woken if `uow` commits
    /// with events.
    pub fn new(
        uow: &UnitOfWork,
        event_repo: Arc<dyn EventStoreRepoTrait>,
        node_identity: Option<Arc<EventNodeIdentity>>,
        worker: Arc<Notify>,
    ) -> Self {
        let stored = Arc::new(AtomicBool::new(false));
        let committed = stored.clone();
        uow.on_commit(move || {
            if committed.load(Ordering::Acquire) {
                worker.notify_one();
            }
        });
        Self {
            event_repo,
            node_identity,
            stored,
        }
    }

    /// Stamps the node identity, if any, on `envelopes`.
    fn stamp(&self, envelopes: &mut [EventEnvelope]) {
        if let Some(identity) = &self.node_identity {
            let snapshot = identity.snapshot();
            for envelope in envelopes {
                envelope.apply_node_identity(&snapshot);
            }
        }
    }
}

#[async_trait]
impl EventSinkTrait for TransactionalEventSink {
    async fn emit_envelope(&self, mut envelope: EventEnvelope) -> Outcome<()> {
        self.stamp(std::slice::from_mut(&mut envelope));
        self.event_repo.insert_event(&envelope).await?;
        self.stored.store(true, Ordering::Release);
        Ok(())
    }

    async fn emit_envelopes(&self, mut envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        if envelopes.is_empty() {
            return Ok(());
        }
        self.stamp(&mut envelopes);
        self.event_repo.insert_events_batch(&envelopes).await?;
        self.stored.store(true, Ordering::Release);
        Ok(())
    }
}
