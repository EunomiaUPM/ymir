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

//! The shared outbound HTTP client: [`ClientTrait`] and its extensions, [`ClientService`] (retries,
//! circuit breakers, metrics) with its pools, and with `ssrf` the anti-SSRF [`SsrfSafeClient`].

mod body;
mod client_ext;
mod client_trait;
pub mod config;
mod refusal;
mod response;
mod service;
#[cfg(feature = "ssrf")]
mod ssrf;
mod trace_context;

pub use body::{HttpBody, Method, Response, StreamBody};
pub use client_ext::ClientExt;
pub use client_trait::ClientTrait;
pub use refusal::refusal_text;
pub use response::ResponseExt;
pub use service::{
    BreakerState, ClientConfig, ClientService, host_aliases, http_client, protocol_client,
    stream_client,
};
#[cfg(feature = "ssrf")]
pub use ssrf::{
    DNS_CACHE_TTL, DnsSafetyError, HostDnsLookup, SsrfSafeClient, SsrfSafeDnsResolver,
    SystemDnsLookup,
};
pub use trace_context::TraceContext;
