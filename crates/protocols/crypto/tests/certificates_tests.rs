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

//! What a certificate says of itself. They are those of the tests of `ymir-trust`.

use ymir_crypto::certs::{Certificate, oid};
use ymir_crypto::keys::PrivateKey;

const LEAF: &str = include_str!("../../trust/tests/chain/leaf.pem");
const INTERMEDIATE: &str = include_str!("../../trust/tests/chain/intermediate.pem");
const ROOT: &str = include_str!("../../trust/tests/chain/root.pem");
const IMPOSTOR_ROOT: &str = include_str!("../../trust/tests/chain/impostor_root.pem");
const EXPIRED: &str = include_str!("../../trust/tests/chain/expired.pem");
const QUALIFIED: &str = include_str!("../../trust/tests/chain/qualified.pem");

fn cert(pem: &str) -> Certificate {
    Certificate::try_from_pem(pem).unwrap()
}

#[test]
fn it_reads_whom_it_is_issued_to() {
    let leaf = cert(LEAF);
    let identifier = leaf.subject_attr(oid::ORGANIZATION_IDENTIFIER);
    assert_eq!(identifier.as_deref(), Some("VATES-B12345678"));
    assert_eq!(leaf.subject_attr(oid::COUNTRY).as_deref(), Some("ES"));
    assert!(leaf.issuer().contains("Intermediate"));
    assert!(!leaf.is_self_signed() && cert(ROOT).is_self_signed());
    assert!(!leaf.is_ca() && cert(INTERMEDIATE).is_ca());
}

/// The name is easy to copy; the signature is not.
#[test]
fn the_issuer_is_who_signed_it() {
    let (intermediate, root, impostor) = (cert(INTERMEDIATE), cert(ROOT), cert(IMPOSTOR_ROOT));
    assert!(intermediate.names_as_issuer(&root));
    assert!(intermediate.names_as_issuer(&impostor));
    assert!(intermediate.verify_signed_by(&root).is_ok());
    assert!(intermediate.verify_signed_by(&impostor).is_err());
}

#[test]
fn its_dates_are_checked() {
    assert!(cert(LEAF).check_validity().is_ok());
    let expired = cert(EXPIRED).check_validity().unwrap_err();
    assert!(expired.reason().contains("expired"));
}

#[test]
fn every_form_is_the_same_certificate() {
    let leaf = cert(LEAF);
    let body: String = LEAF.lines().filter(|l| !l.starts_with("-----")).collect();
    for same in [
        Certificate::try_from_pem(&body),
        Certificate::try_from_x5c(&leaf.x5c()),
        Certificate::try_from_der(leaf.der()),
    ] {
        assert_eq!(same.unwrap().thumbprint_sha256(), leaf.thumbprint_sha256());
    }
    for broken in ["", "not a certificate"] {
        assert!(Certificate::try_from_pem(broken).is_err());
    }
}

#[test]
fn a_bundle_keeps_its_order() {
    let chain = Certificate::chain_from_pem(&format!("{LEAF}{INTERMEDIATE}")).unwrap();
    let subjects: Vec<_> = chain.iter().map(Certificate::subject).collect();
    assert_eq!(
        subjects,
        [cert(LEAF).subject(), cert(INTERMEDIATE).subject()]
    );
}

#[test]
fn it_declares_what_eidas_asks() {
    let seal = cert(QUALIFIED).profile();
    assert!(seal.qualified && seal.qscd);
    assert_eq!(seal.qc_types, ["eseal"]);
    assert!(seal.for_legal_person() && !seal.for_natural_person());
    let plain = cert(LEAF).profile();
    assert!(!plain.qualified && !plain.for_legal_person());
}

#[test]
fn a_key_of_another_certificate_is_refused() {
    assert!(
        cert(LEAF)
            .check_key(&PrivateKey::generate_ed25519())
            .is_err()
    );
}
