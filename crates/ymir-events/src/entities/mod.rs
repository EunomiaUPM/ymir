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

//! Canonical event envelopes, typed payload traits, subscriptions, outbox and filters.

mod commands;
mod dead_letter;
mod delivery;
mod dto;
mod envelope;
mod event_context;
mod event_payload_trait;
mod outbox;
mod queries;
mod resource_action;
mod subscription;
mod topic;
mod topic_pattern;

pub use commands::{CreateSubscriptionDto, PublishEventRequest, UpdateSubscriptionDto};
pub use dead_letter::{DeadLetterRecord, DeadLetterStatus};
pub use delivery::{DeliveryStatus, EventDeliveryRecord};
pub use dto::EntityDeletedDto;
pub use envelope::{
    ActorType, DeliveryClass, EntityRef, EventActor, EventAttestation, EventCategory,
    EventCorrelation, EventEnvelope, EventEnvelopeDraft, EventIntegrity, EventOutcome,
    EventSeverity, EventSource, FlowRefs,
};
pub use event_context::EventContext;
pub use event_payload_trait::EventPayloadTrait;
pub use outbox::{OutboxRecord, OutboxStatus};
pub use queries::{DeadLetterFilter, EventFilter, SubscriptionFilter};
pub use resource_action::ResourceAction;
pub use subscription::{SubscriptionRecord, WebhookDeliveryFormat};
pub use topic::Topic;
pub use topic_pattern::TopicPattern;
