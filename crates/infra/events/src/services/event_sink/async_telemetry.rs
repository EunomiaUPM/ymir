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

//! Non-blocking telemetry sink buffering `DeliveryClass::TelemetryStream` events off request paths.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::warn;
use ymir_core::errors::Outcome;
#[cfg(feature = "sea-orm")]
use ymir_data::repo::sea_orm::UnitOfWork;
use ymir_module_loader::BackgroundWorker;

use crate::entities::{DeliveryClass, EventEnvelope};
#[cfg(feature = "sea-orm")]
use crate::services::event_sink::CommitBuffer;
use crate::services::event_sink::{BuiltEventPipeline, EventSinkTrait};

/// Forwards durable audit events synchronously while queuing telemetry streams in memory.
pub struct AsyncTelemetrySink {
    inner: Arc<dyn EventSinkTrait>,
    queue: TelemetryQueue,
    /// Telemetry of a unit of work, queued only once it commits.
    #[cfg(feature = "sea-orm")]
    held: Option<CommitBuffer>,
}

impl AsyncTelemetrySink {
    /// Default queue capacity and per-flush batch size for background telemetry persistence.
    pub const DEFAULT_QUEUE_CAPACITY: usize = 4096;
    pub const DEFAULT_BATCH_SIZE: usize = 128;

    /// Puts the telemetry queue in front of `pipeline`'s sink and adds its flush worker.
    pub fn wrap(mut pipeline: BuiltEventPipeline, capacity: usize) -> BuiltEventPipeline {
        let (tx, rx) = mpsc::channel(capacity.max(1));
        let inner = pipeline.sink;
        pipeline.workers.push(Box::new(TelemetryFlushWorker::new(
            inner.clone(),
            rx,
            Self::DEFAULT_BATCH_SIZE,
        )));
        pipeline.sink = Arc::new(Self {
            inner,
            queue: TelemetryQueue {
                tx,
                dropped: Arc::new(AtomicU64::new(0)),
            },
            #[cfg(feature = "sea-orm")]
            held: None,
        });
        pipeline
    }

    /// Queues `telemetry`, or holds it until the commit when the sink is bound to a unit of work.
    fn queue_telemetry(&self, telemetry: Vec<EventEnvelope>) {
        #[cfg(feature = "sea-orm")]
        if let Some(held) = &self.held {
            held.hold(telemetry);
            return;
        }
        for envelope in telemetry {
            self.queue.enqueue(envelope);
        }
    }
}

#[async_trait]
impl EventSinkTrait for AsyncTelemetrySink {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        match envelope.delivery_class {
            DeliveryClass::TelemetryStream => {
                self.queue_telemetry(vec![envelope]);
                Ok(())
            }
            DeliveryClass::AuditDurable => self.inner.emit_envelope(envelope).await,
        }
    }

    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        let mut audit = Vec::new();
        let mut telemetry = Vec::new();
        for envelope in envelopes {
            match envelope.delivery_class {
                DeliveryClass::TelemetryStream => telemetry.push(envelope),
                DeliveryClass::AuditDurable => audit.push(envelope),
            }
        }
        self.queue_telemetry(telemetry);
        if audit.is_empty() {
            Ok(())
        } else {
            self.inner.emit_envelopes(audit).await
        }
    }

    /// The pipeline bound to `uow`, with its telemetry queued only after the commit.
    #[cfg(feature = "sea-orm")]
    fn within(&self, uow: &UnitOfWork) -> Option<Arc<dyn EventSinkTrait>> {
        let inner = self.inner.within(uow)?;
        let queue = self.queue.clone();
        let held = CommitBuffer::new(uow, move |telemetry| {
            for envelope in telemetry {
                queue.enqueue(envelope);
            }
        });
        Some(Arc::new(Self {
            inner,
            queue: self.queue.clone(),
            held: Some(held),
        }))
    }
}

/// The in-memory telemetry queue, counting what it drops when full.
#[derive(Clone)]
struct TelemetryQueue {
    tx: mpsc::Sender<EventEnvelope>,
    dropped: Arc<AtomicU64>,
}

impl TelemetryQueue {
    /// Queues `envelope`, or drops it with a warning now and then when the queue is full.
    fn enqueue(&self, envelope: EventEnvelope) {
        if self.tx.try_send(envelope).is_err() {
            let count = self.dropped.fetch_add(1, Ordering::Relaxed) + 1;
            if count == 1 || count.is_multiple_of(256) {
                warn!(
                    dropped = count,
                    "Telemetry event queue full or closed; dropping event"
                );
            }
        }
    }
}

/// Drains queued telemetry envelopes in batches to the underlying sink pipeline.
pub struct TelemetryFlushWorker {
    inner: Arc<dyn EventSinkTrait>,
    rx: mpsc::Receiver<EventEnvelope>,
    batch_size: usize,
}

impl TelemetryFlushWorker {
    pub fn new(
        inner: Arc<dyn EventSinkTrait>,
        rx: mpsc::Receiver<EventEnvelope>,
        batch_size: usize,
    ) -> Self {
        Self {
            inner,
            rx,
            batch_size: batch_size.max(1),
        }
    }

    async fn flush_batch(&mut self, first: EventEnvelope) {
        let mut batch = Vec::with_capacity(self.batch_size);
        batch.push(first);
        while batch.len() < self.batch_size {
            match self.rx.try_recv() {
                Ok(next) => batch.push(next),
                Err(_) => break,
            }
        }
        if let Err(err) = self.inner.emit_envelopes(batch).await {
            warn!(error = ?err, "Failed to flush telemetry event batch");
        }
    }

    async fn drain_remaining(&mut self) {
        while let Ok(first) = self.rx.try_recv() {
            self.flush_batch(first).await;
        }
    }
}

#[async_trait]
impl BackgroundWorker for TelemetryFlushWorker {
    fn name(&self) -> &'static str {
        "telemetry-event-flush"
    }

    async fn run(mut self: Box<Self>, token: CancellationToken) -> Outcome<()> {
        loop {
            tokio::select! {
                _ = token.cancelled() => {
                    self.drain_remaining().await;
                    return Ok(());
                }
                maybe = self.rx.recv() => match maybe {
                    Some(first) => self.flush_batch(first).await,
                    None => return Ok(()),
                }
            }
        }
    }
}
