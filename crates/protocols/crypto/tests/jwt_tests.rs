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

//! A JWT is trusted for its signature, the key that made it, its `typ` and its audience.

use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::Verified;
use ymir_crypto::capabilities::{Signer, Verifier};
use ymir_crypto::dids::{Did, DidBuilder};
use ymir_crypto::integrity::{HasProofPurpose, ProofPurpose};
use ymir_crypto::jwt::{
    HasJwtType, JwksSource, Jwt, JwtCheck, JwtClaims, JwtHeaderTrait, JwtKey, JwtType,
};
use ymir_crypto::keys::{Alg, PrivateKey, PublicKey, SigningCtx};

const RSA_PEM: &str = include_str!("keys/rsa.pem");

/// A body signed as `vc+jwt`, for assertions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Note {
    text: String,
}

impl HasProofPurpose for Note {
    const PURPOSE: ProofPurpose = ProofPurpose::AssertionMethod;
}

impl HasJwtType for Note {
    const TYP: JwtType = JwtType::Vc;
}

/// The same body, but for another use.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Login {
    text: String,
}

impl HasProofPurpose for Login {
    const PURPOSE: ProofPurpose = ProofPurpose::Authentication;
}

impl HasJwtType for Login {
    const TYP: JwtType = JwtType::Vp;
}

fn did() -> Did {
    DidBuilder::new_jwk(RSA_PEM).build().unwrap()
}

fn signed_by(did: Did) -> Jwt<Note> {
    let key = PrivateKey::try_from_pkcs8_pem(RSA_PEM).unwrap();
    let ctx = SigningCtx::new(did, key, "0".to_string());
    let note = Note {
        text: "hello".to_string(),
    };
    let claims = JwtClaims::new(note).with_aud("https://verifier.test");
    Signer::sign_enveloped(&ctx, &claims).unwrap()
}

async fn verify(jwt: &str) -> Outcome<Verified<Jwt<Note>>> {
    Verifier::verify_enveloped(Jwt::parse(jwt)?, JwtCheck::did(None)).await
}

fn encoded(value: &Value) -> String {
    URL_SAFE_NO_PAD.encode(value.to_string())
}

/// `jwt` with other parts; the signature stays unless given.
fn with_parts(jwt: &str, header: Option<Value>, claims: Option<Value>) -> String {
    let parts: Vec<&str> = jwt.split('.').collect();
    let header = header.map_or(parts[0].to_string(), |h| encoded(&h));
    let claims = claims.map_or(parts[1].to_string(), |c| encoded(&c));
    format!("{header}.{claims}.{}", parts[2])
}

#[tokio::test]
async fn a_signed_jwt_says_who_signed_it() {
    let jwt = signed_by(did());
    let verified = verify(jwt.as_str()).await.unwrap();
    assert_eq!(verified.signer_did().unwrap(), &did());
    assert_eq!(verified.body().text, "hello");
    assert_eq!(verified.alg(), &Alg::Rs256);
}

#[tokio::test]
async fn any_change_breaks_it() {
    let jwt = signed_by(did()).as_str().to_string();
    let claims = json!({ "text": "bye", "aud": "https://verifier.test" });
    assert!(verify(&with_parts(&jwt, None, Some(claims))).await.is_err());

    let (signed, _) = jwt.rsplit_once('.').unwrap();
    assert!(verify(&format!("{signed}.")).await.is_err());
    let kid = format!("{}#0", did().id());
    let unsigned = json!({ "alg": "none", "typ": "vc+jwt", "kid": kid });
    let unsigned = with_parts(&jwt, Some(unsigned), None);
    assert!(verify(&unsigned).await.is_err());
}

/// The key is looked for in the DID named, so another's DID does not help.
#[tokio::test]
async fn it_cannot_be_signed_as_another_did() {
    let pem = json!({ "kty": "OKP", "crv": "Ed25519", "x": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo" });
    let other = Did::parse(&format!("did:jwk:{}", encoded(&pem))).unwrap();
    assert!(verify(signed_by(other).as_str()).await.is_err());
}

/// A credential is not a login, even with a good signature.
#[tokio::test]
async fn the_type_has_to_be_the_expected_one() {
    let jwt = signed_by(did());
    let login = Jwt::<Login>::parse(jwt.as_str()).unwrap();
    let refused = Verifier::verify_enveloped(login, JwtCheck::did(None)).await;
    assert!(refused.unwrap_err().reason().contains("typ 'vc+jwt'"));
}

#[tokio::test]
async fn the_audience_is_checked_when_asked() {
    for (audience, accepted) in [
        ("https://verifier.test", true),
        ("https://other.test", false),
    ] {
        let check = JwtCheck::did(Some(audience.to_string()));
        let checked = Verifier::verify_enveloped(signed_by(did()), check).await;
        assert_eq!(checked.is_ok(), accepted, "{audience}");
    }
}

// ===== THE KEY OF THE HEADER =====================================================================

/// The key called `key-1`, and no other.
struct OneKey(PublicKey);

#[async_trait]
impl JwksSource for OneKey {
    async fn key(&self, kid: &str) -> Outcome<PublicKey> {
        match kid {
            "key-1" => PublicKey::parse_from_jwk(&self.0.public_jwk()),
            other => Err(Errors::security(format!("no key {other}"))),
        }
    }
}

/// A token of an OIDC provider, whose `kid` is only a name.
fn named(kid: &str) -> Jwt<Note> {
    let header = json!({ "alg": "RS256", "typ": "vc+jwt", "kid": kid });
    let signed = format!("{}.{}", encoded(&header), encoded(&json!({ "text": "x" })));
    let key = PrivateKey::try_from_pkcs8_pem(RSA_PEM).unwrap();
    let signature = key.sign_bytes(signed.as_bytes(), Alg::Rs256).unwrap();
    Jwt::parse(&format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature))).unwrap()
}

#[tokio::test]
async fn a_named_key_is_only_good_with_its_jwks() {
    let key = PrivateKey::try_from_pkcs8_pem(RSA_PEM).unwrap();
    let source = Arc::new(OneKey(key.public_key()));
    let check = JwtCheck::jwks(source, None);
    let verified = Verifier::verify_enveloped(named("key-1"), check.clone());
    assert!(verified.await.is_ok());
    let unknown = Verifier::verify_enveloped(named("key-2"), check);
    assert!(unknown.await.is_err());

    // Whoever expects a DID does not take a name.
    let refused = Verifier::verify_enveloped(named("key-1"), JwtCheck::did(None));
    assert!(refused.await.is_err());
}

#[test]
fn the_header_names_exactly_one_key() {
    let key = |header: Value| serde_json::from_value::<JwtKey>(header);
    assert!(matches!(
        key(json!({ "kid": "did:web:a.test#1" })),
        Ok(JwtKey::DidKid(_))
    ));
    assert!(matches!(
        key(json!({ "kid": "a" })),
        Ok(JwtKey::NamedKid(_))
    ));
    assert!(key(json!({})).is_err());
    assert!(key(json!({ "kid": "a", "jwk": {} })).is_err());

    let private = json!({ "kty": "OKP", "crv": "Ed25519", "x": "AA", "d": "AA" });
    let private = key(json!({ "jwk": private })).unwrap();
    let refused = private.jwk().err().unwrap();
    assert!(refused.reason().contains("carries a private key"));
}

#[test]
fn what_is_not_a_jwt_is_refused() {
    for text in ["", "a.b", "a.b.c.d", "%.%.%", "e30.e30.e30"] {
        assert!(Jwt::<Value>::parse(text).is_err(), "{text}");
    }
}
