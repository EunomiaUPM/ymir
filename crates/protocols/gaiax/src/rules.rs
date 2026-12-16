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

//! Gaia-X rules for verifying presentations: which credentials are linked or self-issued.

use crate::vc_types as gx;
use ymir_vc::types::{VcRequirement, VcType};

/// Registration numbers and labels are their own nodes, as in Gaia-X.
pub const LINKED_TYPES: [VcType; 9] = [
    gx::VAT_ID,
    gx::COUNTRY_COMPANY_NUMBER,
    gx::TAX_ID,
    gx::LEI_CODE,
    gx::EORI,
    gx::EUID,
    gx::LOCAL_REGISTRATION_NUMBER,
    gx::LABEL,
    gx::PARTICIPANT_COMPLIANCE,
];

/// What a participant issues about itself (CD 4.0.0 PA1.1): its legal person and the Gaia-X terms.
pub const SELF_ISSUED_TYPES: [VcType; 2] = [gx::LEGAL_PERSON, gx::ISSUER];

/// `requirements` plus `gx:LegalPerson` when a linked type is asked for and it is not on its own.
pub fn with_legal_person(requirements: &[VcRequirement]) -> Vec<VcRequirement> {
    let needed = requirements.iter().any(|r| {
        r.options()
            .iter()
            .flatten()
            .any(|t| LINKED_TYPES.contains(t))
    });
    let asked = requirements
        .iter()
        .any(|r| r.single() == Some(&gx::LEGAL_PERSON));
    let mut all = requirements.to_vec();
    if needed && !asked {
        all.push(gx::LEGAL_PERSON.into());
    }
    all
}
