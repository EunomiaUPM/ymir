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


//! The `events` section of an agent's config and the identity of the node that emits.

mod events;
mod events_trait;
mod node_identity;

pub use events::{
    EventSeverityLevel, EventsConfig, KafkaEventsConfig, KafkaFailureMode, KafkaKeyStrategy,
    KafkaSaslMechanism, KafkaSecurityProtocol, KafkaTopicStrategy, LocalStoreEventsConfig,
    OtlpEventsConfig, RemoteBusEventsConfig, StdoutEventsConfig,
};
pub use events_trait::EventsConfigTrait;
pub use node_identity::{EventNodeIdentity, NodeIdentitySnapshot};
