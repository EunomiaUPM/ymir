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

//! The Gaia-X credential types (ontology 2.5.0) and their groups.

use ymir_vc::types::VcType;
use ymir_vc::vcs::VcDocumentBuilder;

/// The `@context` of the Gaia-X ontology the `gx:` terms come from (2.5.0).
pub const GAIA_X_CONTEXT: &str = "https://w3id.org/gaia-x/2.5.0#";

/// `gx:LegalPerson`: the participant, issued by itself (CD 4.0.0 PA1.1).
pub const LEGAL_PERSON: VcType = VcType::from_static("gx:LegalPerson");
/// `gx:Issuer`: accepts the Gaia-X terms and conditions.
pub const ISSUER: VcType = VcType::from_static("gx:Issuer");
/// `gx:LabelCredential`.
pub const LABEL: VcType = VcType::from_static("gx:LabelCredential");
/// `gx:ParticipantComplianceCredential`: the label without a level, read like [`LABEL`].
pub const PARTICIPANT_COMPLIANCE: VcType =
    VcType::from_static("gx:ParticipantComplianceCredential");

pub const COUNTRY_COMPANY_NUMBER: VcType = VcType::from_static("gx:CountryCompanyNumber");
pub const EORI: VcType = VcType::from_static("gx:EORI");
pub const EUID: VcType = VcType::from_static("gx:EUID");
pub const LEI_CODE: VcType = VcType::from_static("gx:LeiCode");
pub const LOCAL_REGISTRATION_NUMBER: VcType = VcType::from_static("gx:LocalRegistrationNumber");
pub const TAX_ID: VcType = VcType::from_static("gx:TaxID");
pub const VAT_ID: VcType = VcType::from_static("gx:VatID");

/// The registration numbers a Gaia-X Notary issues.
pub const REGISTRATION_NUMBERS: [VcType; 7] = [
    VAT_ID,
    COUNTRY_COMPANY_NUMBER,
    LEI_CODE,
    TAX_ID,
    LOCAL_REGISTRATION_NUMBER,
    EORI,
    EUID,
];

/// Every Gaia-X type this crate knows.
pub const ALL: [VcType; 11] = [
    COUNTRY_COMPANY_NUMBER,
    EORI,
    EUID,
    LEI_CODE,
    LOCAL_REGISTRATION_NUMBER,
    TAX_ID,
    VAT_ID,
    LEGAL_PERSON,
    ISSUER,
    LABEL,
    PARTICIPANT_COMPLIANCE,
];

/// Whether `vc_type` is a Gaia-X type (`gx:`).
pub fn is_gaia_x(vc_type: &str) -> bool {
    vc_type
        .get(..3)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("gx:"))
}

/// What Gaia-X adds to a credential of its own: its ontology context and, for a subject described
/// by value, its type (ICAM 25.11 §5.3.3). A credential of another type is left as it is.
pub trait GaiaXDocument {
    fn gaia_x(self) -> Self;
}

impl<ID, ISS, CS> GaiaXDocument for VcDocumentBuilder<ID, ISS, CS> {
    fn gaia_x(self) -> Self {
        if !self.r#type.last().is_some_and(|t| is_gaia_x(t)) {
            return self;
        }
        // Called twice, the context is still added once.
        let builder = match self.context.iter().any(|c| c == GAIA_X_CONTEXT) {
            true => self,
            false => self.context(GAIA_X_CONTEXT),
        };
        builder.typed_subject()
    }
}

/// Whether `vc_type` is a registration number (`gx:VatID`, `gx:LeiCode`…).
pub fn is_registration_number(vc_type: &VcType) -> bool {
    REGISTRATION_NUMBERS.contains(vc_type)
}
