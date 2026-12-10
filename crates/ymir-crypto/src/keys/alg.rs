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

use super::Cryptosuite;
use ymir_core::impl_str_enum;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Alg {
    // HMAC with SHA-2 (symmetric) — RFC 7518 §3.2
    Hs256,
    Hs384,
    Hs512,

    // RSASSA-PKCS1-v1_5 — RFC 7518 §3.3
    Rs256,
    Rs384,
    Rs512,

    // RSASSA-PSS — RFC 7518 §3.5
    Ps256,
    Ps384,
    Ps512,

    // ECDSA — RFC 7518 §3.4 + RFC 8812
    Es256,
    Es384,
    Es512,
    Es256k,

    // EdDSA — RFC 8037 §3.1 (Ed25519 and Ed448)
    EdDsa,

    // Catch-all
    Other(String),
}

impl Alg {
    pub fn from_cryptosuite(suite: &Cryptosuite) -> Self {
        match suite {
            Cryptosuite::EddsaRdfc2022 | Cryptosuite::EddsaJcs2022 => Alg::EdDsa,

            Cryptosuite::EcdsaRdfc2019 | Cryptosuite::EcdsaJcs2019 => Alg::Es256,

            Cryptosuite::RsaSignature2018 => Alg::Rs256,

            Cryptosuite::BbsRdfc2023 => Alg::Other("BBS".to_string()),

            Cryptosuite::Other(s) => Alg::Other(s.clone()),
        }
    }
    /// The algorithms ymir verifies, as announced in metadata.
    pub fn supported() -> Vec<Alg> {
        vec![
            Alg::Rs256,
            Alg::Rs384,
            Alg::Rs512,
            Alg::Ps256,
            Alg::Ps384,
            Alg::Ps512,
            Alg::Es256,
            Alg::EdDsa,
        ]
    }
}

impl_str_enum!(Alg {
    Hs256 => "HS256",
    Hs384 => "HS384",
    Hs512 => "HS512",
    Rs256 => "RS256",
    Rs384 => "RS384",
    Rs512 => "RS512",
    Ps256 => "PS256",
    Ps384 => "PS384",
    Ps512 => "PS512",
    Es256 => "ES256",
    Es384 => "ES384",
    Es512 => "ES512",
    Es256k => "ES256K",
    EdDsa => "EdDSA",
});

