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

//! Event emission sinks: local store, OTLP logs, Kafka, structured stdout, and remote relay.

mod async_telemetry;
#[cfg(feature = "sea-orm")]
mod commit_buffer;
mod composite;
mod event_sink_trait;
#[cfg(feature = "kafka")]
mod kafka;
mod noop;
mod otlp;
mod remote_bus;
mod stdout_json;
#[cfg(feature = "sea-orm")]
mod transactional;

pub use async_telemetry::{AsyncTelemetrySink, TelemetryFlushWorker};
#[cfg(feature = "sea-orm")]
pub(crate) use commit_buffer::CommitBuffer;
pub use composite::{BuiltEventPipeline, CompositeEventSink, EventPipelineBuilder};
#[cfg(feature = "mock")]
pub use event_sink_trait::MockEventSinkTrait;
pub use event_sink_trait::{EventSinkTrait, TypedEventSink};
#[cfg(all(feature = "kafka", feature = "mock"))]
pub use kafka::MockKafkaProducerTrait;
#[cfg(feature = "kafka")]
pub use kafka::{
    KafkaEventSink, KafkaMessage, KafkaOutboxWorker, KafkaProducerTrait, KafkaRouting,
    RdkafkaProducerAdapter,
};
pub use noop::NoopEventSink;
pub use otlp::OtlpEventSink;
pub use remote_bus::RemoteBusSink;
pub use stdout_json::TracingJsonSink;
#[cfg(feature = "sea-orm")]
pub use transactional::TransactionalEventSink;
