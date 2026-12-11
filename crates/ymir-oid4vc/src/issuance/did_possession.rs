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

use serde::{Deserialize, Serialize};
use ymir_crypto::integrity::{HasProofPurpose, ProofPurpose};
use ymir_crypto::jwt::{HasJwtType, JwtType};

/// Proof of possession (OpenID4VCI 1.0 F.1): registered claims only, so just a `typ` and a purpose.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DidPossession {}

impl HasProofPurpose for DidPossession {
    const PURPOSE: ProofPurpose = ProofPurpose::Authentication;
}

/// Required as is by OpenID4VCI 1.0 (F.1).
impl HasJwtType for DidPossession {
    const TYP: JwtType = JwtType::Oid4vciProof;
}
