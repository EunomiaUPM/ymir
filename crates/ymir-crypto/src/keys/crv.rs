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
pub enum Crv {
    // EC family
    P256,
    P384,
    P521,
    Secp256k1,
    // OKP family — signing
    Ed25519,
    Ed448,
    // OKP family — key agreement (ECDH-like)
    X25519,
    X448,
    // Catch-all
    Other(String),
}

impl_str_enum!(Crv {
    P256 => "P-256",
    P384 => "P-384",
    P521 => "P-521",
    Secp256k1 => "secp256k1",
    Ed25519 => "Ed25519",
    Ed448 => "Ed448",
    X25519 => "X25519",
    X448 => "X448",
});

#[cfg(feature = "sea-orm")]
impl_seaorm_via_str!(Crv, 32);
