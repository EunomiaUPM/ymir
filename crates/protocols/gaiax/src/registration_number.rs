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

//! The registration number credentials of Gaia-X (ontology 2.5.0): their subjects, and building one
//! from a certificate.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::cert_numbers::{CertNumber, registration_number};
use crate::vc_types as gx;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::certs::Certificate;
use ymir_vc::types::VcType;

/// `gx:VatID`.
#[derive(Debug, Serialize, Deserialize)]
pub struct VatId {
    pub id: String,
    /// The VAT identification number.
    #[serde(rename = "gx:vatID")]
    pub vat_id: String,
    /// The country where it is registered.
    #[serde(rename = "gx:countryCode", skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
}

/// `gx:LeiCode`.
#[derive(Debug, Serialize, Deserialize)]
pub struct LeiCode {
    pub id: String,
    /// The LEI (ISO 17442, 20 characters; <https://www.gleif.org>).
    #[serde(rename = "leiCode")]
    pub lei_code: String,
    /// The country subdivision (state, region) where it is registered.
    #[serde(
        rename = "gx:subdivisionCountryCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub subdivision_country_code: Option<String>,
    /// The country where it is registered (ISO 3166).
    #[serde(rename = "gx:countryCode")]
    pub country_code: String,
}

/// `gx:TaxID`.
#[derive(Debug, Serialize, Deserialize)]
pub struct TaxId {
    pub id: String,
    /// The company's tax ID, as OpenCorporates identifies it.
    #[serde(rename = "taxID")]
    pub tax_id: String,
}

/// `gx:LocalRegistrationNumber`.
#[derive(Debug, Serialize, Deserialize)]
pub struct LocalRegistrationNumber {
    pub id: String,
    /// The company number issued by the state.
    #[serde(rename = "gx:local")]
    pub local: String,
}

/// `gx:CountryCompanyNumber`: a company number of a national scheme.
#[derive(Debug, Serialize, Deserialize)]
pub struct CountryCompanyNumber {
    pub id: String,
    #[serde(rename = "gx:countryCompanyNumber")]
    pub country_company_number: String,
    /// The numbering scheme, unique within the country.
    #[serde(
        rename = "gx:companyNumberQualifier",
        skip_serializing_if = "Option::is_none"
    )]
    pub company_number_qualifier: Option<String>,
    #[serde(rename = "gx:countryCode")]
    pub country_code: String,
}

/// `gx:EORI`.
#[derive(Debug, Serialize, Deserialize)]
pub struct Eori {
    pub id: String,
    /// The Economic Operators Registration and Identification number.
    #[serde(rename = "gx:eori")]
    pub eori: String,
    /// The country where it is registered.
    #[serde(rename = "gx:country", skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

/// `gx:EUID`.
#[derive(Debug, Serialize, Deserialize)]
pub struct Euid {
    pub id: String,
    /// The European Unique Identifier.
    #[serde(rename = "gx:euid")]
    pub euid: String,
}

/// The subject of a registration number credential of `vc_type`, with its number read from `cert`.
/// EORI and EUID are not in certificates.
pub fn subject_from_certificate(
    vc_type: &VcType,
    subject_id: &str,
    cert: &Certificate,
) -> Outcome<Value> {
    let CertNumber { code, country } = registration_number(cert, vc_type)?;
    let id = subject_id.to_string();
    let subject = if *vc_type == gx::VAT_ID {
        serde_json::to_value(VatId {
            id,
            vat_id: code,
            country_code: Some(country),
        })?
    } else if *vc_type == gx::LEI_CODE {
        serde_json::to_value(LeiCode {
            id,
            lei_code: code,
            subdivision_country_code: None,
            country_code: country,
        })?
    } else if *vc_type == gx::TAX_ID {
        serde_json::to_value(TaxId { id, tax_id: code })?
    } else if *vc_type == gx::LOCAL_REGISTRATION_NUMBER {
        serde_json::to_value(LocalRegistrationNumber { id, local: code })?
    } else if *vc_type == gx::COUNTRY_COMPANY_NUMBER {
        serde_json::to_value(CountryCompanyNumber {
            id,
            country_company_number: code,
            company_number_qualifier: None,
            country_code: country,
        })?
    } else {
        return Err(Errors::not_impl(format!(
            "{vc_type} cannot be built from a certificate"
        )));
    };
    Ok(subject)
}
