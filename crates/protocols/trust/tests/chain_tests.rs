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

//! Which chains reach a trust anchor. The certificates of `chain/` last a hundred years, but
//! `expired.pem`; `impostor_root.pem` has the name of `root.pem` and another key.

use ymir_core::errors::Outcome;
use ymir_core::types::Live;
use ymir_crypto::certs::Certificate;
use ymir_trust::{
    AnchorEntry, CertDecision, CertTrustTrait, ChainValidator, TrustAnchor, TrustNotice,
};

const ROOT: &str = include_str!("chain/root.pem");
const IMPOSTOR_ROOT: &str = include_str!("chain/impostor_root.pem");
const INTERMEDIATE: &str = include_str!("chain/intermediate.pem");
const LEAF: &str = include_str!("chain/leaf.pem");
const EXPIRED: &str = include_str!("chain/expired.pem");
const QUALIFIED: &str = include_str!("chain/qualified.pem");
/// Issued by the root, but not to issue others.
const NOT_A_CA: &str = include_str!("chain/not_a_ca.pem");
const ISSUED_BY_NOT_A_CA: &str = include_str!("chain/issued_by_not_a_ca.pem");

fn certs(pems: &[&str]) -> Vec<Certificate> {
    let read = |pem: &&str| Certificate::try_from_pem(pem).unwrap();
    pems.iter().map(read).collect()
}

fn anchors(pem: &str) -> Vec<TrustAnchor> {
    TrustAnchor::from_entries(vec![AnchorEntry {
        pem: pem.to_string(),
        provider: Some("Test".to_string()),
        country: None,
        service: None,
    }])
}

/// Checks `chain` with `anchor` as the only one.
async fn check(chain: &[&str], anchor: &str) -> Outcome<CertDecision> {
    let validator = ChainValidator::new(Live::new(anchors(anchor)));
    validator.check(&certs(chain)).await
}

#[tokio::test]
async fn a_chain_is_followed_up_to_its_anchor() {
    let decision = check(&[LEAF, INTERMEDIATE], ROOT).await.unwrap();
    assert!(decision.anchor.contains("CN=Root"));
    assert_eq!(decision.path.len(), 3);
    assert_eq!(decision.provider.as_deref(), Some("Test"));
    let identifier = decision.organization_identifier.as_deref();
    assert_eq!(identifier, Some("VATES-B12345678"));
    // Nobody asked for it.
    assert_eq!(decision.revocation, None);

    // An anchor may be in the middle of a longer chain.
    assert!(check(&[LEAF], INTERMEDIATE).await.is_ok());
}

#[tokio::test]
async fn a_chain_that_breaks_on_the_way_is_refused() {
    for (chain, why) in [
        (&[LEAF][..], "does not reach a trust anchor"),
        (&[EXPIRED], "expired"),
        (&[ROOT], "is a trust anchor itself"),
        (&[IMPOSTOR_ROOT], "not signed by its issuer"),
        (
            &[ISSUED_BY_NOT_A_CA, NOT_A_CA],
            "is not a certification authority",
        ),
        (&[], "No certificate"),
    ] {
        let refused = check(chain, ROOT).await.unwrap_err();
        assert!(refused.reason().contains(why), "{}", refused.reason());
    }
}

/// Anyone can make a certificate with the name of an authority, or send its own root.
#[tokio::test]
async fn an_anchor_is_its_key_and_not_its_name() {
    let refused = check(&[LEAF, INTERMEDIATE], IMPOSTOR_ROOT).await;
    let refused = refused.unwrap_err();
    assert!(refused.reason().contains("not signed by its issuer"));

    let refused = check(&[LEAF, INTERMEDIATE, ROOT], QUALIFIED).await;
    let refused = refused.unwrap_err();
    assert!(
        refused
            .reason()
            .contains("is self-signed and not a trust anchor")
    );
}

#[tokio::test]
async fn new_anchors_are_used_at_once() {
    let live = Live::new(Vec::new());
    let validator = ChainValidator::new(live.clone());
    let chain = certs(&[LEAF, INTERMEDIATE]);
    assert!(validator.check(&chain).await.is_err());
    live.set(anchors(ROOT));
    assert!(validator.check(&chain).await.is_ok());
}

#[tokio::test]
async fn only_a_qualified_certificate_of_an_organisation_is_one() {
    let seal = check(&[QUALIFIED], ROOT).await.unwrap();
    seal.require_qualified_organisation().unwrap();
    let leaf = check(&[LEAF, INTERMEDIATE], ROOT).await.unwrap();
    let refused = leaf.require_qualified_organisation().unwrap_err();
    assert!(refused.reason().contains("not an EU qualified certificate"));
}

/// In light mode nothing is refused, but the console says why it is not trusted.
#[tokio::test]
async fn a_notice_tells_and_does_not_refuse() {
    let validator = ChainValidator::new(Live::new(anchors(ROOT)));
    let good = TrustNotice::check(&validator, &certs(&[LEAF, INTERMEDIATE])).await;
    assert!(good.trusted_by.is_some() && good.untrusted.is_none());
    let bad = TrustNotice::check(&validator, &certs(&[LEAF])).await;
    assert!(bad.trusted_by.is_none() && bad.untrusted.is_some());
}
