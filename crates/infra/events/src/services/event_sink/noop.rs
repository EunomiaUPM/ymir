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

//! The sink that drops every event.

use std::sync::Arc;

use async_trait::async_trait;
use ymir_core::errors::Outcome;

use crate::entities::EventEnvelope;
use crate::services::event_bus::EventBus;
use crate::services::event_sink::EventSinkTrait;

/// Drops every event: used when no sink is wired or in lightweight unit tests.
#[derive(Debug, Clone, Default)]
pub struct NoopEventSink;

impl NoopEventSink {
    /// Returns the local bus when provided, or a `NoopEventSink` otherwise.
    pub fn or_bus(bus: Option<EventBus>) -> Arc<dyn EventSinkTrait> {
        match bus {
            Some(bus) => Arc::new(bus),
            None => Arc::new(Self),
        }
    }
}

#[async_trait]
impl EventSinkTrait for NoopEventSink {
    async fn emit_envelope(&self, _: EventEnvelope) -> Outcome<()> {
        Ok(())
    }

    async fn emit_envelopes(&self, _: Vec<EventEnvelope>) -> Outcome<()> {
        Ok(())
    }
}
