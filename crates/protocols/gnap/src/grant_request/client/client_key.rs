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

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ymir_crypto::keys::KeyMaterial;

use super::KeyProof;

/// RFC 9635 §2.3.2; the key goes as `"cert"` or `"jwk"` next to `proof` (§7.1).
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientKey {
    pub proof: KeyProof,
    #[serde(flatten)]
    pub material: KeyMaterial,
}

impl ClientKey {
    pub fn from_jwk(proof: KeyProof, jwk: Value) -> Self {
        Self {
            proof,
            material: KeyMaterial::PublicKey(jwk),
        }
    }

    pub fn from_cert(proof: KeyProof, cert: String) -> Self {
        Self {
            proof,
            material: KeyMaterial::Cert(cert),
        }
    }
}
