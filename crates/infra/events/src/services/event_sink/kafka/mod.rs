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

//! Kafka: topic and key routing, the producer sink, its outbox relay and the rdkafka producer.

mod kafka_producer_trait;
mod outbox_worker;
mod rdkafka_producer;
mod routing;
mod sink;

use std::sync::LazyLock;

use opentelemetry::global;
use opentelemetry::metrics::Counter;

pub use kafka_producer_trait::{KafkaMessage, KafkaProducerTrait};
#[cfg(feature = "mock")]
pub use kafka_producer_trait::MockKafkaProducerTrait;
pub use outbox_worker::KafkaOutboxWorker;
pub use rdkafka_producer::RdkafkaProducerAdapter;
pub use routing::KafkaRouting;
pub use sink::KafkaEventSink;

static KAFKA_SENT: LazyLock<Counter<u64>> = LazyLock::new(|| {
    global::meter("events")
        .u64_counter("events.kafka.sent")
        .build()
});

static KAFKA_FAILED: LazyLock<Counter<u64>> = LazyLock::new(|| {
    global::meter("events")
        .u64_counter("events.kafka.failed")
        .build()
});

static KAFKA_SPOOLED: LazyLock<Counter<u64>> = LazyLock::new(|| {
    global::meter("events")
        .u64_counter("events.kafka.outbox_spooled")
        .build()
});
