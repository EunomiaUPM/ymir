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

//! Repository factory port.

use std::sync::Arc;

#[cfg(feature = "sea-orm")]
use ymir_data::repo::sea_orm::Executor;

use crate::data::repo::traits::{
    EventDeadLetterRepoTrait, EventDeliveryRepoTrait, EventOutboxRepoTrait, EventStoreRepoTrait,
    EventSubscriptionRepoTrait,
};

/// Hands out the repositories the event subsystem works with.
pub trait DataFactoryTrait: Send + Sync {
    fn event_repository(&self) -> Arc<dyn EventStoreRepoTrait>;
    fn subscription_repository(&self) -> Arc<dyn EventSubscriptionRepoTrait>;
    fn delivery_repository(&self) -> Arc<dyn EventDeliveryRepoTrait>;
    fn dlq_repository(&self) -> Arc<dyn EventDeadLetterRepoTrait>;
    fn outbox_repository(&self) -> Arc<dyn EventOutboxRepoTrait>;

    /// The same factory with every repository on `exec` (a unit of work's transaction).
    #[cfg(feature = "sea-orm")]
    fn scoped(&self, exec: &Executor) -> Arc<dyn DataFactoryTrait>;
}
