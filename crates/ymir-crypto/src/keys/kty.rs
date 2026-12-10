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

#[cfg(feature = "sea-orm")]
use ymir_core::impl_seaorm_via_str;
use ymir_core::impl_str_enum;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kty {
    /// Elliptic Curve — RFC 7518 §6.2
    Ec,
    /// RSA — RFC 7518 §6.3
    Rsa,
    /// Octet sequence (symmetric keys, HMAC) — RFC 7518 §6.4
    Oct,
    /// Octet Key Pair (Ed25519/Ed448/X25519/X448) — RFC 8037
    Okp,
    /// Algorithm Key Pair (PQ: ML-DSA, etc.) — draft-ietf-jose-pqc-*
    Akp,
    /// Any other value, as received.
    Other(String),
}

impl_str_enum!(Kty {
    Ec => "EC",
    Rsa => "RSA",
    Oct => "oct",
    Okp => "OKP",
    Akp => "AKP",
});

#[cfg(feature = "sea-orm")]
impl_seaorm_via_str!(Kty, 32);
