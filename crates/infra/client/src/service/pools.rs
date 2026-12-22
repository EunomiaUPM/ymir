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

//! The process-wide [`ClientService`] pools.

use std::sync::{LazyLock, OnceLock};
use std::time::Duration;

use ymir_core::errors::{Errors, Outcome};

use super::ClientService;
use crate::config::HostAliases;

/// What the config gave at boot; none if nobody did when the first pool is used.
static HOST_ALIASES: OnceLock<HostAliases> = OnceLock::new();

pub(crate) fn set_host_aliases(aliases: HostAliases) -> Outcome<()> {
    HOST_ALIASES
        .set(aliases)
        .map_err(|_| Errors::crazy("Host aliases set twice or with the HTTP client already in use"))
}

/// The host aliases of this process, for a client that is not one of its pools.
pub fn host_aliases() -> &'static HostAliases {
    HOST_ALIASES.get_or_init(HostAliases::default)
}

/// Process-wide pool for request/response calls: 10 s per call (retries included), one
/// retry when idempotent, at most 16 in-flight calls per host and a breaker per host.
static CLIENT_SERVICE: LazyLock<ClientService> = LazyLock::new(|| {
    ClientService::builder()
        .host_aliases(host_aliases().clone())
        .concurrency(128)
        .per_host_concurrency(64)
        .deadline(Duration::from_secs(10))
        .max_retries(1)
        .circuit_breaker(5, Duration::from_secs(30))
        .build()
});

/// Pool for protocol calls that wait on another party (a wallet presenting to a verifier, a
/// compliance service checking DIDs, chains and shapes): 90 s per call, no retries.
static PROTOCOL_CLIENT_SERVICE: LazyLock<ClientService> = LazyLock::new(|| {
    ClientService::builder()
        .host_aliases(host_aliases().clone())
        .concurrency(32)
        .per_host_concurrency(16)
        .timeout(Some(Duration::from_secs(90)))
        .deadline(Duration::from_secs(90))
        .max_retries(0)
        .build()
});

/// Pool for proxies and long-lived streams: no overall deadline, tuned keep-alive.
static STREAM_CLIENT_SERVICE: LazyLock<ClientService> = LazyLock::new(|| {
    ClientService::builder()
        .host_aliases(host_aliases().clone())
        .concurrency(128)
        .timeout(None)
        .connect_timeout(Duration::from_secs(10))
        .pool_idle_timeout(Duration::from_secs(90))
        .tcp_keepalive(Duration::from_secs(60))
        .build()
});

/// Shared [`ClientService`] for request/response calls (10 s).
pub fn http_client() -> &'static ClientService {
    &CLIENT_SERVICE
}

/// Shared [`ClientService`] for protocol calls that wait on another party (90 s).
pub fn protocol_client() -> &'static ClientService {
    &PROTOCOL_CLIENT_SERVICE
}

/// Shared [`ClientService`] for proxied and streamed traffic; pair it with `ClientTrait::stream`.
pub fn stream_client() -> &'static ClientService {
    &STREAM_CLIENT_SERVICE
}
