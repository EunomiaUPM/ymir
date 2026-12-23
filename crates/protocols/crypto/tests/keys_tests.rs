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

//! Keys and signatures, against the examples of the RFCs where there is one.

use serde_json::{Value, json};
use ymir_core::utils::decode_url_safe_no_pad;
use ymir_crypto::keys::{Alg, KeyPem, PrivateKey, PublicKey};

const RSA_PEM: &str = include_str!("keys/rsa.pem");

/// RFC 8037 A.2.
fn ed25519_jwk() -> Value {
    json!({
        "kty": "OKP",
        "crv": "Ed25519",
        "x": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo",
    })
}

/// RFC 7515 A.3.1.
fn p256_jwk() -> Value {
    json!({
        "kty": "EC",
        "crv": "P-256",
        "x": "f83OJ3D2xF1Bg8vub9tLe1gHMzV76e8Tus9uPHvRVEU",
        "y": "x_FEzRu9m36HLN_tue659LNpXW6pCyStikYjKIWI5a0",
    })
}

/// Whether `jws` (compact) is signed by `jwk`.
fn is_signed(jws: &str, jwk: &Value, alg: Alg) -> bool {
    let key = PublicKey::parse_from_jwk(jwk).unwrap();
    let (signed, signature) = jws.rsplit_once('.').unwrap();
    let signature = decode_url_safe_no_pad(signature).unwrap();
    key.verify_bytes(signed.as_bytes(), &signature, &alg)
        .is_ok()
}

/// RFC 8037 A.4.
#[test]
fn verifies_the_ed25519_example_of_the_rfc() {
    let jws = "eyJhbGciOiJFZERTQSJ9.RXhhbXBsZSBvZiBFZDI1NTE5IHNpZ25pbmc.\
               hgyY0il_MGCjP0JzlnLWG1PPOt7-09PGcvMg3AIbQR6dWbhijcNR4ki4iylGjg5BhVsPt9g7sVvpAr_MuM0KAg";
    assert!(is_signed(jws, &ed25519_jwk(), Alg::EdDsa));
    let other = jws.replacen("RXhh", "RXhi", 1);
    assert!(!is_signed(&other, &ed25519_jwk(), Alg::EdDsa));
}

/// RFC 7515 A.3. ymir verifies ES256, but does not sign with it.
#[test]
fn verifies_the_es256_example_of_the_rfc() {
    let jws = "eyJhbGciOiJFUzI1NiJ9.\
               eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.\
               DtEhU3ljbEg8L38VWAfUAqOyKAM6-Xx-F4GawxaepmXFCgfTjDxw5djxLa8ISlSApmWQxfKTUJqPP3-Kg6NU1Q";
    assert!(is_signed(jws, &p256_jwk(), Alg::Es256));
    assert!(!is_signed(jws, &p256_jwk(), Alg::Es384));
}

/// RFC 8037 A.3 and RFC 7638 §3.1.
#[test]
fn thumbprints_are_those_of_the_rfcs() {
    let rsa = json!({
        "kty": "RSA",
        "n": "0vx7agoebGcQSuuPiLJXZptN9nndrQmbXEps2aiAFbWhM78LhWx4cbbfAAtVT86zwu1RK7aPFFxuhDR1L6tSoc_BJECPebWKRXjBZCiFV4n3oknjhMstn64tZ_2W-5JsGY4Hc5n9yBXArwl93lqt7_RN5w6Cf0h4QyQ5v-65YGjQR0_FDW2QvzqY368QQMicAtaSqzs8KJZgnYb9c7d0zgdAZHzu6qMQvRL5hajrn1n91CbOpbISD08qNLyrdkt-bFTWhAI4vMQFh6WeZu0fM4lFd2NcRwr3XPksINHaQ-G_xBniIqbw0Ls1jF44-csFCur-kEgU8awapJzKnqDKgw",
        "e": "AQAB",
        "alg": "RS256",
        "kid": "2011-04-29",
    });
    for (jwk, thumbprint) in [
        (ed25519_jwk(), "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k"),
        (rsa, "NzbLsXh8uDCcd-6MNwXF4W_7noWXFZAfHkxZsRGC9Xs"),
    ] {
        let key = PublicKey::parse_from_jwk(&jwk).unwrap();
        assert_eq!(key.jwk_thumbprint().unwrap(), thumbprint);
    }
}

#[test]
fn rsa_signs_and_verifies_with_its_six_algorithms() {
    let key = PrivateKey::try_from_pkcs8_pem(RSA_PEM).unwrap();
    let public = PublicKey::parse_from_jwk(&key.public_jwk()).unwrap();
    for alg in ["RS256", "RS384", "RS512", "PS256", "PS384", "PS512"] {
        let alg: Alg = alg.parse().unwrap();
        let signature = key.sign_bytes(b"data", alg.clone()).unwrap();
        public.verify_bytes(b"data", &signature, &alg).unwrap();
        assert!(public.verify_bytes(b"other", &signature, &alg).is_err());
    }
    let signature = key.sign_bytes(b"data", Alg::Rs256).unwrap();
    assert!(
        public
            .verify_bytes(b"data", &signature, &Alg::Ps256)
            .is_err()
    );
    assert!(key.sign_bytes(b"data", Alg::Hs256).is_err());
}

#[test]
fn a_public_jwk_says_nothing_of_the_private_key() {
    let rsa = PrivateKey::try_from_pkcs8_pem(RSA_PEM).unwrap();
    for key in [PrivateKey::generate_ed25519(), rsa] {
        let jwk = key.public_jwk();
        for private in ["d", "p", "q", "dp", "dq", "qi"] {
            assert!(jwk.get(private).is_none(), "{private}");
        }
    }
}

#[test]
fn a_jwk_that_is_not_a_key_is_refused() {
    let with = |member: &str, value: Value| {
        let mut jwk = p256_jwk();
        jwk[member] = value;
        jwk
    };
    for jwk in [
        json!({}),
        json!({ "kty": "OKP", "crv": "Ed25519" }),
        json!({ "kty": "OKP", "crv": "X25519", "x": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo" }),
        with("x", json!("AAAA")),
        with("crv", json!("P-384")),
        // 32 bytes, but not a point of the curve.
        with("y", json!("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE")),
    ] {
        assert!(PublicKey::parse_from_jwk(&jwk).is_err(), "{jwk}");
    }
}

#[test]
fn a_pem_knows_its_kind() {
    let pem = KeyPem::priv_from_pem(RSA_PEM).unwrap();
    assert_eq!(pem.kty().to_string(), "RSA");
    assert!(PrivateKey::try_from(pem).is_ok());
    assert!(KeyPem::priv_from_pem("not a key").is_err());
}
