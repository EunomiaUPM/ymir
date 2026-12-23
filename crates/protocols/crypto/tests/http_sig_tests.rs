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

//! The HTTP signature of a GNAP request. The base that is signed is also written here by hand, so
//! that `build` and `verify` cannot be wrong in the same way.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::Utc;
use http::{HeaderMap, HeaderName, HeaderValue};
use serde_json::Value;
use sha2::{Digest, Sha256};
use ymir_core::errors::Outcome;
use ymir_crypto::capabilities::{HttpSig, HttpSigKey, SignedRequest};
use ymir_crypto::keys::{KeyMaterial, PrivateKey};

const URL: &str = "https://as.test/gate/access?x=1";
const BODY: &[u8] = b"{\"a\":1}";
const TOKEN: &str = "GNAP token";

/// A client with a bare key, called `client-1`.
struct Client {
    key: PrivateKey,
    material: KeyMaterial,
}

impl Client {
    fn new() -> Self {
        let key = PrivateKey::generate_ed25519();
        let mut jwk = key.public_jwk();
        jwk["kid"] = Value::from("client-1");
        Self {
            key,
            material: KeyMaterial::PublicKey(jwk),
        }
    }

    /// The headers of a request, as ymir writes them.
    fn headers(&self, body: &[u8], token: Option<&str>) -> HeaderMap {
        let key = HttpSigKey {
            material: &self.material,
            key: &self.key,
        };
        let mut headers =
            HttpSig::build(&key, &request(URL, body), "application/json", token).unwrap();
        if let Some(token) = token {
            headers.insert("authorization", token.parse().unwrap());
        }
        headers
    }

    fn verify(&self, headers: &HeaderMap, url: &str, body: &[u8]) -> Outcome<()> {
        HttpSig::verify(headers, &self.material, &request(url, body))
    }

    /// The headers of a request to [`URL`] without body, signed over `components` by hand.
    fn by_hand(&self, components: &[&str], parameters: &str) -> HeaderMap {
        let list: Vec<String> = components.iter().map(|c| format!("\"{c}\"")).collect();
        let parameters = format!("({}){parameters}", list.join(" "));
        let lines = components.iter().map(|component| match *component {
            "@method" => "\"@method\": POST\n".to_string(),
            "@target-uri" => format!("\"@target-uri\": {URL}\n"),
            other => panic!("{other} is not written here"),
        });
        let lines: String = lines.collect();
        let base = format!("{lines}\"@signature-params\": {parameters}");
        let signature = self.key.sign_bytes(base.as_bytes(), self.key.alg());
        let signature = STANDARD.encode(signature.unwrap());

        let mut headers = HeaderMap::new();
        set(
            &mut headers,
            "signature-input",
            &format!("sig1={parameters}"),
        );
        set(&mut headers, "signature", &format!("sig1=:{signature}:"));
        headers
    }
}

fn request<'a>(url: &'a str, body: &'a [u8]) -> SignedRequest<'a> {
    SignedRequest {
        method: "POST",
        url,
        body,
    }
}

fn set(headers: &mut HeaderMap, name: &'static str, value: &str) {
    let value = HeaderValue::from_str(value).unwrap();
    headers.insert(HeaderName::from_static(name), value);
}

fn parameters(created: i64, nonce: &str) -> String {
    format!(";created={created};keyid=\"client-1\";nonce=\"{nonce}\";tag=\"gnap\"")
}

#[test]
fn a_signed_request_is_accepted_once() {
    let client = Client::new();
    let headers = client.headers(BODY, Some(TOKEN));
    client.verify(&headers, URL, BODY).unwrap();
    // Whoever saw it cannot send it again.
    let again = client.verify(&headers, URL, BODY).unwrap_err();
    assert!(again.reason().contains("already used"));
}

#[test]
fn any_change_breaks_it() {
    let client = Client::new();
    let headers = client.headers(BODY, Some(TOKEN));
    let url = "https://as.test/gate/access?x=2";
    assert!(client.verify(&headers, url, BODY).is_err());
    assert!(client.verify(&headers, URL, b"{\"a\":2}").is_err());
    let mut other_token = headers.clone();
    set(&mut other_token, "authorization", "GNAP other");
    assert!(client.verify(&other_token, URL, BODY).is_err());

    let get = SignedRequest {
        method: "GET",
        url: URL,
        body: BODY,
    };
    assert!(HttpSig::verify(&headers, &client.material, &get).is_err());
    // None of the failures spends the nonce.
    client.verify(&headers, URL, BODY).unwrap();
}

/// The digest of RFC 9530, whatever the body says of itself.
#[test]
fn the_digest_is_of_the_body() {
    let headers = Client::new().headers(BODY, None);
    let digest = format!("sha-256=:{}:", STANDARD.encode(Sha256::digest(BODY)));
    assert_eq!(headers["content-digest"], digest.as_str());
}

/// A token that the signature does not cover could have been put there by anyone.
#[test]
fn a_token_has_to_be_covered() {
    let client = Client::new();
    let mut headers = client.headers(BODY, None);
    set(&mut headers, "authorization", TOKEN);
    let refused = client.verify(&headers, URL, BODY).unwrap_err();
    assert!(refused.reason().contains("does not cover `authorization`"));
}

#[test]
fn a_body_has_to_be_covered() {
    let client = Client::new();
    let headers = client.headers(b"", None);
    let refused = client.verify(&headers, URL, BODY).unwrap_err();
    assert!(refused.reason().contains("does not cover `content-digest`"));
}

#[test]
fn another_key_is_refused() {
    let (client, other) = (Client::new(), Client::new());
    let headers = client.headers(BODY, None);
    // With the same `kid`, so only the signature can tell.
    assert!(other.verify(&headers, URL, BODY).is_err());
}

#[test]
fn a_signature_written_by_hand_is_accepted() {
    let client = Client::new();
    let now = Utc::now().timestamp();
    let headers = client.by_hand(&["@method", "@target-uri"], &parameters(now, "hand"));
    client.verify(&headers, URL, b"").unwrap();
}

#[test]
fn it_is_refused_outside_its_time() {
    let client = Client::new();
    let now = Utc::now().timestamp();
    for created in [now - 120, now + 120] {
        let parameters = parameters(created, &format!("at {created}"));
        let headers = client.by_hand(&["@method", "@target-uri"], &parameters);
        let refused = client.verify(&headers, URL, b"").unwrap_err();
        assert!(refused.reason().contains("out of range"), "{created}");
    }
}

/// RFC 9635 §7.3.1: what a GNAP signature must say.
#[test]
fn a_signature_that_is_not_of_gnap_is_refused() {
    let client = Client::new();
    let both = ["@method", "@target-uri"];
    let now = Utc::now().timestamp();
    let good = parameters(now, "rules");
    for (components, parameters, why) in [
        (&both[..1], good.clone(), "does not cover `@target-uri`"),
        (&both[1..], good.clone(), "does not cover `@method`"),
        (&both, good.replace("gnap", "other"), "tag=\"gnap\""),
        (&both, good.replace("client-1", "client-2"), "`keyid`"),
        (&both, format!("{good};alg=\"ed25519\""), "`alg`"),
        (
            &both,
            good.replace(&format!(";created={now}"), ""),
            "`created`",
        ),
    ] {
        let headers = client.by_hand(components, &parameters);
        let refused = client.verify(&headers, URL, b"").unwrap_err();
        assert!(refused.reason().contains(why), "{}", refused.reason());
    }
}

/// Header by header, so that a broken one gives an error and not a panic.
#[test]
fn malformed_headers_are_refused() {
    let client = Client::new();
    let headers = client.headers(b"", None);
    for (name, value) in [
        ("signature-input", ""),
        ("signature-input", "sig1"),
        ("signature-input", "sig1=\"@method\""),
        ("signature-input", "sig1=(\"@method"),
        ("signature-input", "sig1=(@method)"),
        ("signature-input", "sig1=();keyid=\"client-1"),
        ("signature", "sig1=abc"),
        ("signature", "sig1=:%%:"),
        ("signature", "sig2=:AAAA:"),
    ] {
        let mut broken = headers.clone();
        set(&mut broken, name, value);
        assert!(client.verify(&broken, URL, b"").is_err(), "{name}: {value}");
    }
    assert!(client.verify(&HeaderMap::new(), URL, b"").is_err());
}

/// GNAP4DS §7.1: without `kid` there is nothing to call the key by.
#[test]
fn a_bare_key_needs_a_kid() {
    let key = PrivateKey::generate_ed25519();
    let material = KeyMaterial::PublicKey(key.public_jwk());
    let key = HttpSigKey {
        material: &material,
        key: &key,
    };
    assert!(HttpSig::build(&key, &request(URL, BODY), "application/json", None).is_err());
}
