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

//! What the Kafka sink and relay send through: a message and the producer that sends it.

use async_trait::async_trait;
use ymir_core::errors::Outcome;

/// Serialized Kafka record handed to the producer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaMessage {
    pub topic: String,
    pub key: String,
    pub payload: Vec<u8>,
    pub headers: Vec<(String, String)>,
}

/// Sends one Kafka message; mocked in tests, `RdkafkaProducerAdapter` in production.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait KafkaProducerTrait: Send + Sync + 'static {
    async fn produce(&self, msg: KafkaMessage) -> Outcome<()>;
}
