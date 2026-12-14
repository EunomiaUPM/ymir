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

use std::str::FromStr;
use std::sync::LazyLock;
use std::time::Duration;

use chrono::Utc;

use ymir_cache::TtlMap;
use ymir_core::errors::{Errors, Outcome};
use crate::certs::Certificate;
use crate::keys::{Alg, KeyMaterial, PublicKey};

use super::HttpSigKey;

/// How far `created` may be from our clock, either way.
const MAX_CLOCK_SKEW_SECS: i64 = 30;
/// How long a used `nonce` is remembered.
const NONCE_TTL: Duration = Duration::from_secs(300);
/// Most nonces remembered; when full, the oldest go first.
const MAX_SEEN: usize = 100_000;

/// The `keyid`: the JWK's `kid`, or the base64url SHA-256 of the certificate's DER (GNAP4DS §7.1).
pub(super) fn keyid(material: &KeyMaterial) -> Outcome<String> {
    match material {
        KeyMaterial::Cert(pem) => Ok(Certificate::try_from_pem(pem)?.thumbprint_sha256()),
        KeyMaterial::PublicKey(jwk) => jwk
            .get("kid")
            .and_then(|kid| kid.as_str())
            .map(str::to_string)
            .ok_or_else(|| Errors::security("A JWK client key must carry `kid` (GNAP4DS §7.1)")),
    }
}

/// The JWK's `alg` if it has one (RFC 9635 §7.3.1), else the key's own.
pub(super) fn signing_alg(key: &HttpSigKey) -> Alg {
    jwk_alg(key.material).unwrap_or_else(|| key.key.alg())
}

/// The JWK's `alg` if it has one, else the usual one for the key type.
pub(super) fn verifying_alg(material: &KeyMaterial, key: &PublicKey) -> Alg {
    jwk_alg(material).unwrap_or(match key {
        PublicKey::Rsa { .. } => Alg::Rs256,
        PublicKey::Ed25519 { .. } => Alg::EdDsa,
        PublicKey::P256 { .. } => Alg::Es256,
    })
}

fn jwk_alg(material: &KeyMaterial) -> Option<Alg> {
    let alg = material.jwk()?.get("alg")?.as_str()?;
    let Ok(alg) = Alg::from_str(alg);
    Some(alg)
}

/// Seconds since the Unix epoch.
pub(super) fn unix_now() -> i64 {
    Utc::now().timestamp()
}

/// Fails if `created` is further than [`MAX_CLOCK_SKEW_SECS`] from now, either way.
pub(super) fn check_clock_skew(created: i64) -> Outcome<()> {
    let now = unix_now();
    if (now - created).abs() > MAX_CLOCK_SKEW_SECS {
        return Err(Errors::security(format!(
            "Signature `created` out of range (created={created}, now={now}, \
             max_skew={MAX_CLOCK_SKEW_SECS}s)"
        )));
    }
    Ok(())
}

/// Fails if this key already used `nonce` in the last [`NONCE_TTL`]. Kept in this
/// process's memory: instances behind a balancer do not share it.
pub(super) fn check_nonce(keyid: &str, nonce: &str) -> Outcome<()> {
    static SEEN: LazyLock<TtlMap<String, ()>> =
        LazyLock::new(|| TtlMap::new(NONCE_TTL, MAX_SEEN));
    if SEEN.insert(format!("{keyid} {nonce}"), ()).is_some() {
        return Err(Errors::security("Signature `nonce` already used"));
    }
    Ok(())
}
