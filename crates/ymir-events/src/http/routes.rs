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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

//! Paths of the events API.

/// The events themselves, at the root of the API.
pub struct EventRoutes;

impl EventRoutes {
    pub const ROOT: &'static str = "/";
    /// Server-sent events.
    pub const STREAM: &'static str = "/stream";
    /// Read state of the caller.
    pub const UNREAD_COUNT: &'static str = "/unread-count";
    pub const READ_ALL: &'static str = "/read-all";
    pub const BY_ID: &'static str = "/{id}";
    pub const READ: &'static str = "/{id}/read";
    pub const DELIVERIES: &'static str = "/{id}/deliveries";
}

pub struct SubscriptionRoutes;

impl SubscriptionRoutes {
    pub const PREFIX: &'static str = "/subscriptions";
    pub const ROOT: &'static str = "/";
    pub const BY_ID: &'static str = "/{id}";
}

/// Dead letter queue.
pub struct DlqRoutes;

impl DlqRoutes {
    pub const PREFIX: &'static str = "/dlq";
    pub const ROOT: &'static str = "/";
    pub const REPLAY_ALL: &'static str = "/replay-all";
    pub const BY_ID: &'static str = "/{id}";
    pub const REPLAY: &'static str = "/{id}/replay";
}
