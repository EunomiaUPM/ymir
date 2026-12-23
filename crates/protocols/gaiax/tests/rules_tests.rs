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

//! What Gaia-X adds to what is asked for, and the digests of a label.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use ymir_gaiax::label::CompliantCredential;
use ymir_gaiax::rules::with_legal_person;
use ymir_gaiax::vc_types as gx;
use ymir_vc::types::{VcRequirement, VcType};

/// A number says nothing of the holder unless its legal person points to it.
#[test]
fn a_number_is_asked_for_with_its_legal_person() {
    let legal_person: VcRequirement = gx::LEGAL_PERSON.into();
    let number: VcRequirement = gx::VAT_ID.into();
    let other: VcRequirement = VcType::from_static("Other").into();
    for (asked, expected) in [
        (
            vec![number.clone()],
            vec![number.clone(), legal_person.clone()],
        ),
        (
            vec![legal_person.clone(), number.clone()],
            vec![legal_person.clone(), number.clone()],
        ),
        (vec![other.clone()], vec![other.clone()]),
    ] {
        assert_eq!(with_legal_person(&asked), expected);
    }
}

/// Of the canonical payload, so it does not depend on how the issuer wrote it.
#[test]
fn a_digest_is_of_the_canonical_payload() {
    let jwt = |payload: &str| {
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"EdDSA","kid":"k"}"#);
        format!("{header}.{}.AAAA", URL_SAFE_NO_PAD.encode(payload))
    };
    let hash = Sha256::digest(br#"{"a":1,"iss":"did:web:i.test"}"#);
    let expected = format!("sha256-{hash:x}");
    for payload in [
        r#"{"a":1,"iss":"did:web:i.test"}"#,
        r#"{ "iss": "did:web:i.test", "a": 1.0 }"#,
    ] {
        let digest = CompliantCredential::digest_of(&jwt(payload)).unwrap();
        assert_eq!(digest, expected);
    }
}
