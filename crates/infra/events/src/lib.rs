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

//! Unified dataspace event envelope, the payload trait each crate implements, and composable
//! delivery sinks.
//!
//! Producers emit typed `EventPayloadTrait` values through `EventSinkTrait` / `TypedEventSink` (with
//! caller `EventContext`), which fan out across local Postgres/webhooks (`EventBus`),
//! OpenTelemetry Logs (`OtlpEventSink`), Apache Kafka (`KafkaEventSink`), structured stdout, or a
//! remote bus API.

pub mod config;
pub mod data;
pub mod entities;
pub mod http;
pub mod services;
pub mod setup;

/// Service id, also the mount path segment of the API.
pub const SERVICE_NAME: &str = "events";

pub use entities::{
    ActorType, DeliveryClass, EntityDeletedDto, EntityRef, EventActor, EventAttestation,
    EventCategory, EventContext, EventCorrelation, EventEnvelope, EventEnvelopeDraft,
    EventIntegrity, EventOutcome, EventPayloadTrait, EventSeverity, EventSource, FlowRefs,
    OutboxRecord, OutboxStatus, ResourceAction, Topic, TopicPattern, WebhookDeliveryFormat,
};
#[cfg(feature = "sea-orm")]
pub use services::event_bus::PendingEventsWorker;
pub use services::event_bus::{
    DeadLetterView, DeliveryView, EventBus, EventDispatcher, EventView, RetryPolicy, RetryWorker,
    SubscriptionView,
};
#[cfg(feature = "mock")]
pub use services::event_sink::MockEventSinkTrait;
#[cfg(all(feature = "kafka", feature = "mock"))]
pub use services::event_sink::MockKafkaProducerTrait;
#[cfg(feature = "sea-orm")]
pub use services::event_sink::TransactionalEventSink;
pub use services::event_sink::{
    AsyncTelemetrySink, BuiltEventPipeline, CompositeEventSink, EventPipelineBuilder,
    EventSinkTrait, NoopEventSink, OtlpEventSink, RemoteBusSink, TelemetryFlushWorker,
    TracingJsonSink, TypedEventSink,
};
#[cfg(feature = "kafka")]
pub use services::event_sink::{
    KafkaEventSink, KafkaMessage, KafkaOutboxWorker, KafkaProducerTrait, KafkaRouting,
    RdkafkaProducerAdapter,
};
#[cfg(feature = "sea-orm")]
pub use setup::EventsModule;
pub use setup::StandaloneEventsModule;
