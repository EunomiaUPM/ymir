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

//! Envelopes, subscriptions, deliveries, a jitter-free policy and a bus over mocked repos.

use std::sync::Arc;

use chrono::Utc;
use serde_json::json;
use ymir_core::types::Secret;
use ymir_core::types::access::Visibility;
use ymir_events::data::repo::traits::{
    MockEventDeadLetterRepoTrait, MockEventDeliveryRepoTrait, MockEventStoreRepoTrait,
    MockEventSubscriptionRepoTrait,
};
use ymir_events::entities::{DeliveryStatus, EventDeliveryRecord};
use ymir_events::entities::{SubscriptionRecord, WebhookDeliveryFormat};
use ymir_events::{EventBus, EventEnvelope, RetryPolicy, Topic, TopicPattern};
use ymir_oauth::Owner;

pub const USER: &str = "user-1";

/// Owner of every record in these tests: [`USER`], private.
pub fn owner() -> Owner {
    Owner::new(USER, "/admin/upm".parse().unwrap(), Visibility::Private)
}

pub fn envelope(topic: &str) -> EventEnvelope {
    EventEnvelope::new(
        owner(),
        Topic::new(topic).unwrap(),
        "tests",
        1,
        None,
        json!({ "transfer": "urn:uuid:1" }),
    )
}

/// Active subscription of [`USER`] to every topic using the canonical envelope format.
pub fn subscription(
    id: &str,
    callback_address: &str,
    secret: Option<&str>,
    retry_limit: Option<u32>,
) -> SubscriptionRecord {
    subscription_with_format(
        id,
        callback_address,
        secret,
        retry_limit,
        WebhookDeliveryFormat::Envelope,
    )
}

/// Active subscription with explicit webhook payload format.
pub fn subscription_with_format(
    id: &str,
    callback_address: &str,
    secret: Option<&str>,
    retry_limit: Option<u32>,
    delivery_format: WebhookDeliveryFormat,
) -> SubscriptionRecord {
    SubscriptionRecord {
        id: id.to_string(),
        owner: owner(),
        callback_address: callback_address.to_string(),
        topic_pattern: TopicPattern::match_all(),
        secret: secret.map(|s| Secret::new(s.to_string())),
        headers: None,
        retry_limit,
        delivery_format,
        active: true,
        created_at: Utc::now(),
        updated_at: None,
        expiration_time: None,
    }
}

/// Failed delivery of `event` to `subscription_id` after `attempts` attempts, due now.
pub fn delivery(
    id: &str,
    event: &EventEnvelope,
    subscription_id: &str,
    attempts: u32,
) -> EventDeliveryRecord {
    EventDeliveryRecord {
        id: id.to_string(),
        owner: owner(),
        event_id: event.id.to_string(),
        subscription_id: subscription_id.to_string(),
        status: DeliveryStatus::Failed,
        attempts,
        last_attempt_at: Some(Utc::now()),
        next_retry_at: Some(Utc::now()),
        error_message: Some("HTTP 503".to_string()),
        response_status_code: Some(503),
        delivered_at: None,
        created_at: Utc::now(),
    }
}

/// Default policy without jitter and with a short timeout.
pub fn policy() -> RetryPolicy {
    RetryPolicy {
        jitter_factor: 0.0,
        timeout_secs: 2,
        ..RetryPolicy::default()
    }
}

/// Mocked repositories of the bus, configured by each test before building it.
#[derive(Default)]
pub struct Repos {
    pub events: MockEventStoreRepoTrait,
    pub subscriptions: MockEventSubscriptionRepoTrait,
    pub deliveries: MockEventDeliveryRepoTrait,
    pub dead_letters: MockEventDeadLetterRepoTrait,
}

impl Repos {
    pub fn bus(self) -> EventBus {
        EventBus::new(
            Arc::new(self.events),
            Arc::new(self.subscriptions),
            Arc::new(self.deliveries),
            Arc::new(self.dead_letters),
            policy(),
            16,
        )
    }
}
