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

//! Documents with embedded proofs (`eddsa-jcs-2022`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ymir_core::errors::Outcome;
use ymir_core::utils::encode_url_safe_no_pad;
use ymir_crypto::capabilities::{Signer, Verifier};
use ymir_crypto::dids::Did;
use ymir_crypto::integrity::{Canon, HasProofPurpose, HashAlg, ProofPurpose, Proofed};
use ymir_crypto::keys::{PrivateKey, SigningCtx};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Offer {
    #[serde(rename = "@context")]
    context: String,
    price: u32,
}

impl HasProofPurpose for Offer {
    const PURPOSE: ProofPurpose = ProofPurpose::AssertionMethod;
}

fn offer() -> Offer {
    Offer {
        context: "https://www.w3.org/ns/credentials/v2".to_string(),
        price: 10,
    }
}

fn signer() -> SigningCtx {
    let key = PrivateKey::generate_ed25519();
    let jwk = encode_url_safe_no_pad(key.public_jwk().to_string());
    let did = Did::parse(&format!("did:jwk:{jwk}")).unwrap();
    SigningCtx::new(did, key, "0".to_string())
}

/// Reads `document` as it would arrive, and checks it.
async fn check(document: Value) -> Outcome<()> {
    let document: Proofed<Offer> = serde_json::from_value(document)?;
    Verifier::verify_embedded(document).await.map(|_| ())
}

#[tokio::test]
async fn a_signed_document_travels_as_json() {
    let ctx = signer();
    let signed = Signer::sign_embedded(offer(), &ctx).unwrap();
    let json = serde_json::to_value(&signed).unwrap();
    assert_eq!(json["proof"]["cryptosuite"], "eddsa-jcs-2022");
    assert_eq!(json["proof"]["proofPurpose"], "assertionMethod");
    check(json).await.unwrap();

    let verified = Verifier::verify_embedded(signed).await.unwrap();
    let signers: Vec<_> = verified.signer_dids().collect();
    assert_eq!(signers, [ctx.did()]);
}

/// What is signed is the document and also how: neither can change.
#[tokio::test]
async fn any_change_breaks_it() {
    let signed = Signer::sign_embedded(offer(), &signer()).unwrap();
    let signed = serde_json::to_value(&signed).unwrap();
    let other = signer();
    let other = format!("{}#0", other.did());
    for (pointer, value) in [
        ("/price", json!(1)),
        ("/@context", json!("https://other.test")),
        ("/proof/proofPurpose", json!("authentication")),
        ("/proof/cryptosuite", json!("eddsa-rdfc-2022")),
        ("/proof/verificationMethod", json!(other)),
        ("/proof/proofValue", json!("z11111")),
        ("/proof/proofValue", json!("not multibase")),
        ("/proof", json!([])),
    ] {
        let mut changed = signed.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        assert!(check(changed).await.is_err(), "{pointer}");
    }
}

/// Every proof has to be good: one is not enough.
#[tokio::test]
async fn a_set_of_proofs_is_checked_whole() {
    let signed = Signer::sign_embedded_set(offer(), &[signer(), signer()]).unwrap();
    let mut signed = serde_json::to_value(&signed).unwrap();
    check(signed.clone()).await.unwrap();

    signed["proof"][1]["proofValue"] = signed["proof"][0]["proofValue"].clone();
    assert!(check(signed).await.is_err());
    assert!(Signer::sign_embedded_set(offer(), &[]).is_err());
}

/// RFC 8785 §3.2.3: members by their UTF-16 code units, numbers as ECMAScript writes them.
#[test]
fn the_canonical_form_is_that_of_the_rfc() {
    let value = json!({ "b": 1.0, "a": [true, null, "€\n"], "\u{20ac}": 1e21, "A": 0.002 });
    let canon = Canon::new(&value).unwrap();
    let expected = "{\"A\":0.002,\"a\":[true,null,\"€\\n\"],\"b\":1,\"€\":1e+21}";
    assert_eq!(canon.as_str(), expected);
    assert_eq!(canon.digest(HashAlg::Sha256).len(), 32);
}
