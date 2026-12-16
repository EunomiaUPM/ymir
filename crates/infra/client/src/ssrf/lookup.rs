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

use std::net::SocketAddr;

use async_trait::async_trait;

/// Hostname lookup behind [`SsrfSafeDnsResolver`](super::SsrfSafeDnsResolver), replaceable in tests.
#[async_trait]
pub trait HostDnsLookup: Send + Sync + 'static {
    async fn lookup(&self, domain: &str) -> Result<Vec<SocketAddr>, std::io::Error>;
}

/// The OS resolver, through `tokio::net::lookup_host`.
pub struct SystemDnsLookup;

#[async_trait]
impl HostDnsLookup for SystemDnsLookup {
    async fn lookup(&self, domain: &str) -> Result<Vec<SocketAddr>, std::io::Error> {
        let addrs = tokio::net::lookup_host((domain, 0)).await?;
        Ok(addrs.map(|a| SocketAddr::new(a.ip(), 0)).collect())
    }
}
