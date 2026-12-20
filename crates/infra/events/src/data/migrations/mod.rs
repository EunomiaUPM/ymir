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

//! Event bus migrations, one per table.

use sea_orm_migration::prelude::*;

pub mod m20241123_0000001_subscriptions;
pub mod m20260601_0000002_events;
pub mod m20260601_0000003_event_deliveries;
pub mod m20260601_0000004_dead_letter_queue;
pub mod m20261113_0000005_event_read_states;
pub mod m20261113_0000006_event_outbox;

/// Event bus tables, in creation order.
pub fn get_events_migrations() -> Vec<Box<dyn MigrationTrait>> {
    vec![
        Box::new(m20241123_0000001_subscriptions::Migration),
        Box::new(m20260601_0000002_events::Migration),
        Box::new(m20260601_0000003_event_deliveries::Migration),
        Box::new(m20260601_0000004_dead_letter_queue::Migration),
        Box::new(m20261113_0000005_event_read_states::Migration),
        Box::new(m20261113_0000006_event_outbox::Migration),
    ]
}

/// Migrator over the event bus tables alone.
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        get_events_migrations()
    }
}
