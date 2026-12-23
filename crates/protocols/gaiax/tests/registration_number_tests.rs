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

//! Registration numbers read from a certificate. They are those of the tests of `ymir-trust`.

use ymir_crypto::certs::Certificate;
use ymir_gaiax::cert_numbers::{registration_number, registration_numbers};
use ymir_gaiax::registration_number::subject_from_certificate;
use ymir_gaiax::vc_types as gx;

/// `VATES-B12345678+NTRES-12345`.
const TWO_NUMBERS: &str = include_str!("../../trust/tests/chain/qualified.pem");
/// Without `organizationIdentifier`.
const NONE: &str = include_str!("../../trust/tests/chain/not_a_ca.pem");

fn cert(pem: &str) -> Certificate {
    Certificate::try_from_pem(pem).unwrap()
}

#[test]
fn each_type_takes_its_number() {
    let cert = cert(TWO_NUMBERS);
    for (vc_type, code) in [
        (gx::VAT_ID, "ESB12345678"),
        (gx::TAX_ID, "ESB12345678"),
        (gx::LOCAL_REGISTRATION_NUMBER, "ES12345"),
        (gx::COUNTRY_COMPANY_NUMBER, "12345"),
    ] {
        let number = registration_number(&cert, &vc_type).unwrap();
        assert_eq!(
            (number.code.as_str(), number.country.as_str()),
            (code, "ES")
        );
    }
    let offered: Vec<_> = registration_numbers(&cert)
        .into_iter()
        .map(|(t, _)| t)
        .collect();
    assert!(offered.contains(&gx::VAT_ID) && !offered.contains(&gx::LEI_CODE));
}

#[test]
fn what_the_certificate_does_not_say_is_not_made_up() {
    for vc_type in [gx::LEI_CODE, gx::EORI, gx::EUID, gx::LABEL] {
        assert!(
            registration_number(&cert(TWO_NUMBERS), &vc_type).is_err(),
            "{vc_type}"
        );
    }
    assert!(registration_numbers(&cert(NONE)).is_empty());
}

#[test]
fn the_subject_has_the_names_of_the_ontology() {
    let subject = subject_from_certificate(&gx::VAT_ID, "urn:x#cs", &cert(TWO_NUMBERS)).unwrap();
    let expected =
        serde_json::json!({ "id": "urn:x#cs", "gx:vatID": "ESB12345678", "gx:countryCode": "ES" });
    assert_eq!(subject, expected);
}
