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

mod body;
mod client_ext;
mod client_trait;
mod metrics;
mod pools;
mod resilience;
mod response;
mod service;
mod trace_context;

pub use body::{HttpBody, Method, Response, StreamBody};
pub use client_ext::ClientExt;
pub use client_trait::ClientTrait;
pub use pools::{http_client, protocol_client, stream_client};
pub use resilience::BreakerState;
pub use response::ResponseExt;
pub use service::{ClientConfig, ClientService};
pub use trace_context::TraceContext;
