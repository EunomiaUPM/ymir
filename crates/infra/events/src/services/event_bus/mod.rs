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

//! The event bus.

mod deliverer;
mod deliveries;
mod dispatcher;
#[cfg(feature = "sea-orm")]
mod pending_events_worker;
mod policy;
mod service;
mod views;
mod worker;

pub use dispatcher::EventDispatcher;
#[cfg(feature = "sea-orm")]
pub use pending_events_worker::PendingEventsWorker;
pub use policy::RetryPolicy;
pub use service::EventBus;
pub use views::{DeadLetterView, DeliveryView, EventView, SubscriptionView};
pub use worker::RetryWorker;
