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

//! Resilient outbound client: per-host bulkheads, circuit breakers, jittered retries and
//! metrics ([`ClientService`]), with the process-wide pools built from it.

mod client_service;
mod metrics;
mod pools;
mod resilience;

pub use client_service::{ClientConfig, ClientService};
pub(crate) use pools::set_host_aliases;
pub use pools::{host_aliases, http_client, protocol_client, stream_client};
pub use resilience::BreakerState;
