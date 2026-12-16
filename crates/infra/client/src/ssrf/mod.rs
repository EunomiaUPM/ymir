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

//! Anti-SSRF outbound client: a DNS resolver that pins only public IPs ([`SsrfSafeDnsResolver`]),
//! safe redirects and bounded reads ([`SsrfSafeClient`]); a blocked target is [`DnsSafetyError`].

mod client;
mod errors;
mod lookup;
mod resolver;

pub use client::SsrfSafeClient;
pub use errors::DnsSafetyError;
pub use lookup::{HostDnsLookup, SystemDnsLookup};
pub use resolver::{DNS_CACHE_TTL, SsrfSafeDnsResolver};
