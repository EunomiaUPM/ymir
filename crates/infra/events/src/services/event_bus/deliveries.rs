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

//! The deliveries a stored event gets: the subscriptions it matches and a pending record for each.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;
use ymir_core::errors::Outcome;
use ymir_oauth::Owner;

use crate::data::repo::traits::EventSubscriptionRepoTrait;
use crate::entities::{
    DeliveryStatus, EventDeliveryRecord, EventEnvelope, SubscriptionRecord, Topic,
};

/// Subscriptions matching one owner and topic, kept while a batch is published.
pub(super) struct Subscribers {
    owner: Owner,
    topic: Topic,
    subs: Arc<Vec<SubscriptionRecord>>,
}

/// Subscriptions matching `envelope`, asked once per owner and topic within a batch.
pub(super) async fn subscribers(
    repo: &dyn EventSubscriptionRepoTrait,
    known: &mut Vec<Subscribers>,
    envelope: &EventEnvelope,
) -> Outcome<Arc<Vec<SubscriptionRecord>>> {
    let seen = known
        .iter()
        .find(|k| k.owner == envelope.visibility_owner && k.topic == envelope.topic);
    if let Some(seen) = seen {
        return Ok(seen.subs.clone());
    }
    let subs = Arc::new(
        repo.get_matching_subscriptions(&envelope.visibility_owner, &envelope.topic)
            .await?,
    );
    known.push(Subscribers {
        owner: envelope.visibility_owner.clone(),
        topic: envelope.topic.clone(),
        subs: subs.clone(),
    });
    Ok(subs)
}

/// A pending delivery of `event` to `sub`, which the retry worker attempts from `next_retry_at`.
pub(super) fn pending_delivery(
    event: &EventEnvelope,
    sub: &SubscriptionRecord,
    next_retry_at: DateTime<Utc>,
) -> EventDeliveryRecord {
    EventDeliveryRecord {
        id: format!("urn:uuid:{}", Uuid::new_v4()),
        owner: sub.owner.clone(),
        event_id: event.id.to_string(),
        subscription_id: sub.id.clone(),
        status: DeliveryStatus::Pending,
        attempts: 0,
        last_attempt_at: None,
        next_retry_at: Some(next_retry_at),
        error_message: None,
        response_status_code: None,
        delivered_at: None,
        created_at: Utc::now(),
    }
}
