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

//! Repository traits.

mod event_dead_letter_repo_trait;
mod event_delivery_repo_trait;
mod event_outbox_repo_trait;
mod event_store_repo_trait;
mod event_subscription_repo_trait;

pub use event_dead_letter_repo_trait::EventDeadLetterRepoTrait;
pub use event_delivery_repo_trait::EventDeliveryRepoTrait;
pub use event_outbox_repo_trait::EventOutboxRepoTrait;
pub use event_store_repo_trait::{EventStoreRepoTrait, StoredEvent};
pub use event_subscription_repo_trait::EventSubscriptionRepoTrait;

#[cfg(feature = "mock")]
pub use event_dead_letter_repo_trait::MockEventDeadLetterRepoTrait;
#[cfg(feature = "mock")]
pub use event_delivery_repo_trait::MockEventDeliveryRepoTrait;
#[cfg(feature = "mock")]
pub use event_outbox_repo_trait::MockEventOutboxRepoTrait;
#[cfg(feature = "mock")]
pub use event_store_repo_trait::MockEventStoreRepoTrait;
#[cfg(feature = "mock")]
pub use event_subscription_repo_trait::MockEventSubscriptionRepoTrait;
