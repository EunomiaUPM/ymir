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

//! Whether a certificate is revoked: OCSP first (RFC 6960, the responder its AIA gives), its CRL
//! when OCSP gives no answer (the distribution point it gives). Answers are kept until their
//! `nextUpdate` (an hour without one); "not known", a minute.

mod answer;
mod crl;
mod der;
mod ocsp;
mod revocation_checker;
mod revocation_status;
mod urls;

pub use revocation_checker::RevocationChecker;
pub use revocation_status::RevocationStatus;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ymir_core::errors::Errors;

/// How long an answer without `nextUpdate` is kept, and how old an OCSP one may be.
const DEFAULT_TTL: i64 = 3600;
/// How long "not known" is kept, so that a responder that is down does not slow every request.
const UNKNOWN_TTL: i64 = 60;
/// Clock difference allowed with a responder or a CRL issuer.
const SKEW: i64 = 300;
/// Most answers and CRLs kept; when full, the ones that expire first go.
const MAX_KEPT: usize = 1_000;

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// From now until `until` (Unix time); nothing if it has passed.
fn lasting(until: i64) -> Duration {
    Duration::from_secs((until - now()).max(0) as u64)
}

fn bad<E: std::error::Error + Send + Sync + 'static>(why: &str, e: E) -> Errors {
    Errors::read("revocation", why).with_source(e)
}
