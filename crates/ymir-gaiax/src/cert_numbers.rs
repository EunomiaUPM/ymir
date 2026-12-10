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

//! Registration numbers read from the `organizationIdentifier` of a certificate (ETSI EN 319 412-1,
//! e.g. `VATES-B12345678+NTRES-12345`). EORI and EUID are not in certificates.

use crate::vc_types as gx;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_crypto::keys::{Certificate, oid};
use ymir_vc::VcType;

/// The types a certificate can give, in the order they are offered.
pub const FROM_CERTIFICATE: [VcType; 5] = [
    gx::VAT_ID,
    gx::LEI_CODE,
    gx::TAX_ID,
    gx::LOCAL_REGISTRATION_NUMBER,
    gx::COUNTRY_COMPANY_NUMBER,
];

/// The number of `vc_type` in `cert`, as Gaia-X writes it, and the certificate's country.
///
/// - `LeiCode`: the 20-char ISO 17442 LEI (no prefix, no country).
/// - `VatId`: `<country><number>` e.g. `FR12345678901`.
/// - `TaxId`: `<country><number>` (accepts TIN or VAT in the cert).
/// - `LocalRegistrationNumber`: `<country><number>`.
/// - `CountryCompanyNumber`: `<number>` (NTR, the country apart).
pub fn registration_number(cert: &Certificate, vc_type: &VcType) -> Outcome<(String, String)> {
    let cert_country = subject_attr(cert, oid::COUNTRY)?;
    let org_id_raw = subject_attr(cert, oid::ORGANIZATION_IDENTIFIER)?;

    let allowed_prefixes: &[&str] = if *vc_type == gx::LEI_CODE {
        &["LEI"]
    } else if *vc_type == gx::VAT_ID {
        &["VAT"]
    } else if *vc_type == gx::TAX_ID {
        &["TIN", "VAT"]
    } else if [gx::LOCAL_REGISTRATION_NUMBER, gx::COUNTRY_COMPANY_NUMBER].contains(vc_type) {
        &["NTR"]
    } else {
        return Err(Errors::not_impl(
            format!("VC type {vc_type} cannot be derived from certificate"),
            None,
        ));
    };

    let etsi_part = org_id_raw
        .split('+')
        .find(|part| {
            allowed_prefixes
                .iter()
                .any(|p| part.len() >= 6 && part.starts_with(p) && part.chars().nth(5) == Some('-'))
        })
        .ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                format!(
                    "Certificate organizationIdentifier does not contain a {vc_type} \
                 value (expected one of prefixes {allowed_prefixes:?})"
                ),
                None,
            )
        })?;

    let prefix_country = &etsi_part[3..5];
    if prefix_country != cert_country {
        return Err(Errors::format(
            BadFormat::Received,
            format!(
                "Country mismatch: cert country '{cert_country}' vs prefix country '{prefix_country}'"
            ),
            None,
        ));
    }

    let identifier = etsi_part.split_once('-').map(|(_, id)| id).unwrap_or("");

    // The country goes apart, in `gx:countryCode`.
    let code = if [gx::LEI_CODE, gx::COUNTRY_COMPANY_NUMBER].contains(vc_type) {
        identifier.to_string()
    } else {
        format!("{prefix_country}{identifier}")
    };

    Ok((code, cert_country))
}

/// Every number `cert` gives, with its type ([`FROM_CERTIFICATE`] order).
pub fn registration_numbers(cert: &Certificate) -> Vec<(VcType, String)> {
    FROM_CERTIFICATE
        .into_iter()
        .filter_map(|t| {
            registration_number(cert, &t)
                .ok()
                .map(|(code, _)| (t, code))
        })
        .collect()
}

fn subject_attr(cert: &Certificate, oid: &str) -> Outcome<String> {
    cert.subject_attr(oid).ok_or_else(|| {
        Errors::format(
            BadFormat::Received,
            format!("Certificate missing required subject attribute {oid}"),
            None,
        )
    })
}
