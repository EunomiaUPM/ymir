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

//! The sink that holds envelopes until a unit of work commits, for sinks that cannot join it.

use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;
use ymir_core::errors::Outcome;
use ymir_data::repo::sea_orm::UnitOfWork;

use crate::entities::EventEnvelope;
use crate::services::event_sink::EventSinkTrait;

/// Holds envelopes until the unit of work commits, then hands them to its release; a rollback
/// drops them.
pub(crate) struct CommitBuffer {
    held: Arc<Mutex<Vec<EventEnvelope>>>,
}

impl CommitBuffer {
    /// A buffer bound to `uow` whose envelopes go to `release` after the commit.
    pub(crate) fn new(
        uow: &UnitOfWork,
        release: impl FnOnce(Vec<EventEnvelope>) + Send + 'static,
    ) -> Self {
        let held = Arc::new(Mutex::new(Vec::new()));
        let committed = held.clone();
        uow.on_commit(move || {
            let envelopes = std::mem::take(&mut *lock(&committed));
            if !envelopes.is_empty() {
                release(envelopes);
            }
        });
        Self { held }
    }

    /// Keeps `envelopes` until the commit.
    pub(crate) fn hold(&self, envelopes: Vec<EventEnvelope>) {
        lock(&self.held).extend(envelopes);
    }
}

#[async_trait]
impl EventSinkTrait for CommitBuffer {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        self.hold(vec![envelope]);
        Ok(())
    }

    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        self.hold(envelopes);
        Ok(())
    }
}

/// The held envelopes, even if a panic poisoned the lock.
fn lock(held: &Mutex<Vec<EventEnvelope>>) -> MutexGuard<'_, Vec<EventEnvelope>> {
    held.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
