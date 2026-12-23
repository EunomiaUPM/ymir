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

//! DIDs, their URLs and what a document lets each key do.

use serde_json::json;
use ymir_crypto::dids::{Did, DidBuilder, DidDocument, DidType, Kid};
use ymir_crypto::integrity::ProofPurpose;
use ymir_crypto::keys::PrivateKey;

const RSA_PEM: &str = include_str!("keys/rsa.pem");

/// The examples of the did:web method, and our own local hosts, which have no TLS.
#[test]
fn a_did_web_says_where_its_document_is() {
    for (did, url) in [
        (
            "did:web:w3c-ccg.github.io",
            "https://w3c-ccg.github.io/.well-known/did.json",
        ),
        (
            "did:web:w3c-ccg.github.io:user:alice",
            "https://w3c-ccg.github.io/user/alice/did.json",
        ),
        (
            "did:web:example.com%3A3000:user:alice",
            "https://example.com:3000/user/alice/did.json",
        ),
        (
            "did:web:localhost%3A1500",
            "http://localhost:1500/.well-known/did.json",
        ),
        (
            "did:web:host.docker.internal%3A1500",
            "http://host.docker.internal:1500/.well-known/did.json",
        ),
    ] {
        let Did::Web(web) = Did::parse(did).unwrap() else {
            panic!("{did} is a did:web")
        };
        assert_eq!(web.get_web_url(), url);
        assert_eq!(web.id(), did);
    }
}

/// Only names that are local are called without TLS, not those that begin like one.
#[test]
fn a_public_host_is_always_called_with_tls() {
    for host in ["localhost.example.com", "127.0.0.1.example.com"] {
        let Did::Web(web) = Did::parse(&format!("did:web:{host}")).unwrap() else {
            panic!("{host} is a did:web")
        };
        assert!(web.get_web_url().starts_with("https://"), "{host}");
    }
}

#[test]
fn the_builder_writes_what_the_parser_reads() {
    let web = DidBuilder::new_web("example.com", Some("a/b"), Some(3000));
    let web = web.build().unwrap();
    assert_eq!(web.id(), "did:web:example.com%3A3000:a:b");
    assert_eq!(Did::parse(web.id()).unwrap(), web);

    let jwk = DidBuilder::new_jwk(RSA_PEM).build().unwrap();
    assert_eq!(jwk.r#type(), DidType::Jwk);
    assert_eq!(Did::parse(&format!("{}#0", jwk.id())).unwrap(), jwk);
}

#[test]
fn other_methods_and_kids_without_fragment_are_refused() {
    assert!(Did::parse("did:key:z6Mk").is_err());
    assert!(Did::parse("https://example.com").is_err());
    for kid in ["did:web:example.com", "did:web:example.com#", "key-1"] {
        assert!(Kid::parse(kid).is_err(), "{kid}");
    }
    let kid = Kid::parse("did:web:example.com#key-1").unwrap();
    assert_eq!(kid.to_string(), "did:web:example.com#key-1");
}

#[tokio::test]
async fn a_did_jwk_resolves_to_its_own_key() {
    let did = DidBuilder::new_jwk(RSA_PEM).build().unwrap();
    let kid = Kid::new(did, "0");
    let key = kid.get_key(&ProofPurpose::AssertionMethod).await.unwrap();
    let own = PrivateKey::try_from_pkcs8_pem(RSA_PEM).unwrap();
    assert_eq!(key.public_jwk(), own.public_jwk());
}

#[tokio::test]
async fn a_did_jwk_that_carries_no_key_does_not_resolve() {
    for did in ["did:jwk:e30", "did:jwk:%%%"] {
        let kid = Kid::parse(&format!("{did}#0")).unwrap();
        assert!(
            kid.get_key(&ProofPurpose::Authentication).await.is_err(),
            "{did}"
        );
    }
}

// ===== DOCUMENTS =================================================================================

fn document_with(keys: &[&str]) -> DidDocument {
    let did = Did::parse("did:web:example.com").unwrap();
    let key = |id: &&str| (PrivateKey::generate_ed25519(), id.to_string());
    DidDocument::base(&did, keys.iter().map(key).collect())
}

fn kid(fragment: &str) -> Kid {
    Kid::parse(&format!("did:web:example.com#{fragment}")).unwrap()
}

#[test]
fn a_key_only_does_what_the_document_says() {
    let mut document = document_with(&["key-1"]);
    document.assertion_method = None;
    let key = kid("key-1");
    assert!(
        document
            .resolve_key(&key, &ProofPurpose::Authentication)
            .is_ok()
    );
    for purpose in [ProofPurpose::AssertionMethod, ProofPurpose::KeyAgreement] {
        assert!(document.resolve_key(&key, &purpose).is_err(), "{purpose}");
    }
    assert!(
        document
            .resolve_key(&kid("key-2"), &ProofPurpose::Authentication)
            .is_err()
    );
}

/// DID Core lets a document write its own ids as `#fragment`.
#[test]
fn relative_ids_are_of_the_document() {
    let mut document = serde_json::to_value(document_with(&["key-1"])).unwrap();
    document["authentication"] = json!(["#key-1"]);
    document["verificationMethod"][0]["id"] = json!("#key-1");
    let document: DidDocument = serde_json::from_value(document).unwrap();
    let purpose = ProofPurpose::Authentication;
    assert!(document.resolve_key(&kid("key-1"), &purpose).is_ok());

    let other = Kid::parse("did:web:other.com#key-1").unwrap();
    assert!(document.resolve_key(&other, &purpose).is_err());
}

#[test]
fn a_deleted_key_leaves_no_reference() {
    let mut document = document_with(&["key-1"]);
    document.add_key(&PrivateKey::generate_ed25519(), Some("key-2"));
    document.delete_key("key-1");
    let text = serde_json::to_string(&document).unwrap();
    assert!(!text.contains("key-1") && text.contains("key-2"));

    document.delete_key("key-2");
    assert!(document.verification_method.is_empty());
    assert!(document.authentication.is_none());
}
