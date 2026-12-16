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

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::redirect::Policy as RedirectPolicy;
use url::{Host, Url};

use super::{DnsSafetyError, HostDnsLookup, SystemDnsLookup};
use crate::errors::{BadFormat, Errors, Outcome};

/// Default TTL of the validated DNS answers pinned by [`SsrfSafeDnsResolver`].
pub const DNS_CACHE_TTL: Duration = Duration::from_secs(30);
const MAX_DNS_CACHE_ENTRIES: usize = 1024;

#[derive(Clone)]
enum CachedDnsOutcome {
    Allowed(Vec<SocketAddr>),
    ForbiddenPrivate,
    ResolutionFailed,
}

struct CachedDnsEntry {
    checked_at: Instant,
    outcome: CachedDnsOutcome,
}

/// `reqwest` resolver that only lets public IPs through and pins them for `ttl` against DNS rebinding.
#[derive(Clone)]
pub struct SsrfSafeDnsResolver {
    lookup: Arc<dyn HostDnsLookup>,
    cache: Arc<RwLock<HashMap<String, CachedDnsEntry>>>,
    ttl: Duration,
}

impl SsrfSafeDnsResolver {
    /// Resolver backed by the OS resolver, with a [`DNS_CACHE_TTL`] cache.
    pub fn system() -> Self {
        Self::with_lookup(Arc::new(SystemDnsLookup), DNS_CACHE_TTL)
    }

    /// Resolver backed by a custom [`HostDnsLookup`] and cache TTL.
    pub fn with_lookup(lookup: Arc<dyn HostDnsLookup>, ttl: Duration) -> Self {
        Self {
            lookup,
            cache: Arc::new(RwLock::new(HashMap::new())),
            ttl,
        }
    }

    /// Redirect policy that caps the hops and checks every target against the anti-SSRF rules.
    pub fn redirect_policy(max_redirects: usize) -> RedirectPolicy {
        RedirectPolicy::custom(move |attempt| {
            if attempt.previous().len() >= max_redirects {
                return attempt.error("too many redirects");
            }
            if let Err(err) = Self::validate_static_url(attempt.url()) {
                return attempt.error(err);
            }
            attempt.follow()
        })
    }

    /// Parses `raw_url` and checks it against the static and DNS anti-SSRF rules.
    pub async fn ensure_url(&self, raw_url: &str) -> Outcome<Url> {
        let parsed = Url::parse(raw_url)
            .map_err(|e| Errors::format(BadFormat::Received, format!("invalid URL: {e}")))?;
        self.ensure_parsed_url(&parsed).await?;
        Ok(parsed)
    }

    /// Checks a parsed URL against the static and DNS anti-SSRF rules.
    pub async fn ensure_parsed_url(&self, parsed: &Url) -> Outcome<()> {
        Self::validate_static_url(parsed).map_err(Errors::domain)?;
        if let Some(Host::Domain(domain)) = parsed.host() {
            self.resolve_domain(domain).await.map_err(Errors::domain)?;
        }
        Ok(())
    }

    /// Resolves `domain` and returns its pinned, globally routable addresses.
    pub async fn resolve_domain(&self, domain: &str) -> Result<Vec<SocketAddr>, DnsSafetyError> {
        let lower = Self::normalize_domain(domain);
        if lower.is_empty() {
            return Err(DnsSafetyError::ResolutionFailed);
        }
        if let Ok(ip) = lower.parse::<IpAddr>() {
            return if Self::is_global_ip(ip) {
                Ok(vec![SocketAddr::new(ip, 0)])
            } else {
                Err(DnsSafetyError::ForbiddenPrivateIp)
            };
        }
        if Self::is_blocked_hostname(&lower) {
            return Err(DnsSafetyError::ForbiddenHost(
                "local or internal target host blocked",
            ));
        }

        if let Some(cached) = self.get_cached(&lower) {
            return Self::outcome_to_result(cached);
        }

        let outcome = match self.lookup.lookup(&lower).await {
            Ok(raw_addrs) => {
                let mut pinned = Vec::with_capacity(raw_addrs.len());
                let mut has_private = false;
                for addr in raw_addrs {
                    let ip = addr.ip();
                    if !Self::is_global_ip(ip) {
                        has_private = true;
                        break;
                    }
                    let normalized = SocketAddr::new(ip, 0);
                    if !pinned.contains(&normalized) {
                        pinned.push(normalized);
                    }
                }
                if has_private {
                    CachedDnsOutcome::ForbiddenPrivate
                } else if pinned.is_empty() {
                    CachedDnsOutcome::ResolutionFailed
                } else {
                    CachedDnsOutcome::Allowed(pinned)
                }
            }
            Err(_) => CachedDnsOutcome::ResolutionFailed,
        };

        self.put_cached(lower, outcome.clone());
        Self::outcome_to_result(outcome)
    }

    /// Rejects non-HTTP(S) schemes, non-global IP literals and local or internal hostnames.
    pub fn validate_static_url(parsed: &Url) -> Result<(), DnsSafetyError> {
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(DnsSafetyError::ForbiddenHost(
                "unsupported target URL scheme",
            ));
        }
        match parsed.host() {
            Some(Host::Ipv4(ip)) if !Self::is_global_ipv4(ip) => Err(
                DnsSafetyError::ForbiddenHost("private, loopback, or reserved target IP blocked"),
            ),
            Some(Host::Ipv6(ip)) if !Self::is_global_ipv6(ip) => Err(
                DnsSafetyError::ForbiddenHost("private, loopback, or reserved target IP blocked"),
            ),
            Some(Host::Domain(domain)) => {
                let lower = Self::normalize_domain(domain);
                if Self::is_blocked_hostname(&lower) {
                    Err(DnsSafetyError::ForbiddenHost(
                        "local or internal target host blocked",
                    ))
                } else {
                    Ok(())
                }
            }
            Some(_) => Ok(()),
            None => Err(DnsSafetyError::ResolutionFailed),
        }
    }

    /// Whether `lower_domain` is `localhost`, `*.localhost` or `*.internal`.
    pub fn is_blocked_hostname(lower_domain: &str) -> bool {
        lower_domain == "localhost"
            || lower_domain.ends_with(".localhost")
            || lower_domain.ends_with(".internal")
    }

    /// Whether an IP address is globally routable (IANA, RFC 6890).
    pub fn is_global_ip(ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(v4) => Self::is_global_ipv4(v4),
            IpAddr::V6(v6) => Self::is_global_ipv6(v6),
        }
    }

    /// Whether an IPv4 address is globally routable (IANA, RFC 6890).
    pub fn is_global_ipv4(ip: Ipv4Addr) -> bool {
        let octets = ip.octets();
        if octets[0] == 0 {
            return false;
        }
        if ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || ip.is_multicast()
            || ip.is_documentation()
            || ip.is_broadcast()
        {
            return false;
        }
        if octets[0] == 100 && (octets[1] & 0b1100_0000) == 64 {
            return false;
        }
        if octets[0] == 192 && octets[1] == 0 && octets[2] == 0 {
            return false;
        }
        if octets[0] == 198 && (octets[1] & 0xfe) == 18 {
            return false;
        }
        if octets[0] >= 240 {
            return false;
        }
        true
    }

    /// Whether an IPv6 address is globally routable (IANA, RFC 6890 and the transition RFCs).
    pub fn is_global_ipv6(ip: Ipv6Addr) -> bool {
        if ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() {
            return false;
        }
        if let Some(v4) = ip.to_ipv4_mapped() {
            return Self::is_global_ipv4(v4);
        }
        let segs = ip.segments();
        // `0000::/8` (RFC 4291): `::/96`, SIIT `::ffff:0:0/96` and NAT64 `64:ff9b::/96`, `64:ff9b:1::/48`.
        if (segs[0] & 0xff00) == 0x0000 {
            return false;
        }
        // Discard-only `100::/64` (RFC 6666).
        if segs[0] == 0x0100 && segs[1..=3] == [0, 0, 0] {
            return false;
        }
        // Teredo `2001::/32` (RFC 4380) and documentation `2001:db8::/32`.
        if segs[0] == 0x2001 && (segs[1] == 0x0000 || segs[1] == 0x0db8) {
            return false;
        }
        // 6to4 `2002::/16` (RFC 3056, deprecated by RFC 7526).
        if segs[0] == 0x2002 {
            return false;
        }
        // Unique local `fc00::/7`, link-local `fe80::/10` and deprecated site-local `fec0::/10`.
        if (segs[0] & 0xfe00) == 0xfc00
            || (segs[0] & 0xffc0) == 0xfe80
            || (segs[0] & 0xffc0) == 0xfec0
        {
            return false;
        }
        true
    }

    fn normalize_domain(domain: &str) -> String {
        domain
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim_end_matches('.')
            .to_ascii_lowercase()
    }

    fn outcome_to_result(outcome: CachedDnsOutcome) -> Result<Vec<SocketAddr>, DnsSafetyError> {
        match outcome {
            CachedDnsOutcome::Allowed(addrs) => Ok(addrs),
            CachedDnsOutcome::ForbiddenPrivate => Err(DnsSafetyError::ForbiddenPrivateIp),
            CachedDnsOutcome::ResolutionFailed => Err(DnsSafetyError::ResolutionFailed),
        }
    }

    fn get_cached(&self, domain: &str) -> Option<CachedDnsOutcome> {
        let guard = self.cache.read().ok()?;
        let entry = guard.get(domain)?;
        (entry.checked_at.elapsed() < self.ttl).then(|| entry.outcome.clone())
    }

    fn put_cached(&self, domain: String, outcome: CachedDnsOutcome) {
        if let Ok(mut guard) = self.cache.write() {
            if guard.len() >= MAX_DNS_CACHE_ENTRIES {
                guard.retain(|_, v| v.checked_at.elapsed() < self.ttl);
                if guard.len() >= MAX_DNS_CACHE_ENTRIES {
                    guard.clear();
                }
            }
            guard.insert(
                domain,
                CachedDnsEntry {
                    checked_at: Instant::now(),
                    outcome,
                },
            );
        }
    }
}

impl Resolve for SsrfSafeDnsResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let this = self.clone();
        Box::pin(async move {
            let addrs = this
                .resolve_domain(name.as_str())
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}
