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

//! What every module emits to, the typed helpers on top of it, and the delegating impls for
//! options and pointers.

use std::sync::Arc;

use async_trait::async_trait;
use ymir_core::errors::Outcome;
#[cfg(feature = "sea-orm")]
use ymir_data::repo::sea_orm::UnitOfWork;

use crate::entities::{EventContext, EventPayloadTrait};
use crate::entities::{EventEnvelope, EventSource};

/// Destination receiving canonical v2 [`EventEnvelope`] records.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait EventSinkTrait: Send + Sync {
    /// Emits a canonical immutable event envelope through this sink.
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()>;

    /// Emits multiple envelopes; sinks may persist or forward them as one batch.
    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        for envelope in envelopes {
            self.emit_envelope(envelope).await?;
        }
        Ok(())
    }

    /// This sink bound to `uow`'s transaction, or `None` when it cannot write inside one.
    #[cfg(feature = "sea-orm")]
    fn within(&self, _uow: &UnitOfWork) -> Option<Arc<dyn EventSinkTrait>> {
        None
    }
}

/// Typed convenience helpers implemented automatically for every [`EventSinkTrait`].
#[async_trait]
pub trait TypedEventSink: EventSinkTrait {
    /// Serializes `payload` into a canonical envelope stamped with `ctx` and emits it.
    async fn emit<P: EventPayloadTrait>(&self, ctx: &EventContext, payload: &P) -> Outcome<()> {
        let envelope = payload.to_envelope(ctx, EventSource::for_crate(P::CRATE_NAME))?;
        self.emit_envelope(envelope).await
    }

    /// [`Self::emit`] for callers that must not fail with it: a failure is only logged.
    async fn emit_or_warn<P: EventPayloadTrait>(&self, ctx: &EventContext, payload: &P) {
        if let Err(e) = self.emit(ctx, payload).await {
            tracing::warn!("Failed to emit event {}: {e}", payload.topic());
        }
    }

    /// Materializes a slice of `(ctx, payload)` pairs and emits them in one batch.
    async fn emit_batch<P: EventPayloadTrait>(&self, items: &[(&EventContext, &P)]) -> Outcome<()> {
        if items.is_empty() {
            return Ok(());
        }
        let mut envelopes = Vec::with_capacity(items.len());
        let source = EventSource::for_crate(P::CRATE_NAME);
        for (ctx, payload) in items {
            envelopes.push(payload.to_envelope(ctx, source.clone())?);
        }
        self.emit_envelopes(envelopes).await
    }
}

impl<T: EventSinkTrait + ?Sized> TypedEventSink for T {}

#[async_trait]
impl<T: EventSinkTrait> EventSinkTrait for Option<T> {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        match self {
            Some(sink) => sink.emit_envelope(envelope).await,
            None => Ok(()),
        }
    }

    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        match self {
            Some(sink) => sink.emit_envelopes(envelopes).await,
            None => Ok(()),
        }
    }

    #[cfg(feature = "sea-orm")]
    fn within(&self, uow: &UnitOfWork) -> Option<Arc<dyn EventSinkTrait>> {
        self.as_ref().and_then(|sink| sink.within(uow))
    }
}

#[async_trait]
impl<T: EventSinkTrait + ?Sized> EventSinkTrait for &T {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        (**self).emit_envelope(envelope).await
    }

    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        (**self).emit_envelopes(envelopes).await
    }

    #[cfg(feature = "sea-orm")]
    fn within(&self, uow: &UnitOfWork) -> Option<Arc<dyn EventSinkTrait>> {
        (**self).within(uow)
    }
}

#[async_trait]
impl<T: EventSinkTrait + ?Sized> EventSinkTrait for Arc<T> {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        (**self).emit_envelope(envelope).await
    }

    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        (**self).emit_envelopes(envelopes).await
    }

    #[cfg(feature = "sea-orm")]
    fn within(&self, uow: &UnitOfWork) -> Option<Arc<dyn EventSinkTrait>> {
        (**self).within(uow)
    }
}
