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

//! HTTP Message Signatures (RFC 9421) as GNAP uses them (RFC 9635 §7.3.1, GNAP4DS §7.1).

mod base;
mod checks;
mod headers;

use base64::{Engine, engine::general_purpose::STANDARD};
use http::{HeaderMap, HeaderValue};
use rand::Rng;
use rand::distributions::Alphanumeric;

use crate::keys::{KeyMaterial, KeySource, PrivateKey};
use ymir_core::errors::{Errors, Outcome};

use base::signature_base;
use checks::{check_clock_skew, check_nonce, keyid, signing_alg, unix_now, verifying_alg};
use headers::{check_digest, digest, header, parse_signature_input, signature_value};

const LABEL: &str = "sig1";

/// The request a signature covers: shared by signing and verifying. An empty body is no body.
pub struct SignedRequest<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub body: &'a [u8],
}

/// The key that signs, as presented in `client.key`, and its private half.
pub struct HttpSigKey<'a> {
    pub material: &'a KeyMaterial,
    pub key: &'a PrivateKey,
}

/// Signs outgoing GNAP requests and checks incoming ones.
pub struct HttpSig;

impl HttpSig {
    // ===== SIGNING — CLIENT SIDE =================================================================

    /// The signature headers of an outgoing request; with a body, also its `content-*` headers.
    /// The caller sets `authorization` itself.
    pub fn build(
        key: &HttpSigKey,
        req: &SignedRequest,
        content_type: &str,
        authorization: Option<&str>,
    ) -> Outcome<HeaderMap> {
        let alg = signing_alg(key);
        let keyid = keyid(key.material)?;

        let mut headers = HeaderMap::new();
        let mut components = vec!["@method", "@target-uri"];
        if !req.body.is_empty() {
            insert(&mut headers, "content-digest", &digest(req.body))?;
            insert(&mut headers, "content-length", &req.body.len().to_string())?;
            insert(&mut headers, "content-type", content_type)?;
            components.extend(["content-digest", "content-length", "content-type"]);
        }
        if let Some(authorization) = authorization {
            insert(&mut headers, "authorization", authorization)?;
            components.push("authorization");
        }

        let list = components
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(" ");
        let signature_params = format!(
            "({list});created={};keyid=\"{keyid}\";nonce=\"{}\";tag=\"gnap\"",
            unix_now(),
            random_nonce_32(),
        );
        let components: Vec<String> = components.into_iter().map(String::from).collect();
        let base = signature_base(&components, &signature_params, req, &headers)?;
        let signature = key.key.sign_bytes(base.as_bytes(), alg)?;

        headers.remove("authorization");
        insert(
            &mut headers,
            "signature-input",
            &format!("{LABEL}={signature_params}"),
        )?;
        insert(
            &mut headers,
            "signature",
            &format!("{LABEL}=:{}:", STANDARD.encode(signature)),
        )?;
        Ok(headers)
    }

    // ===== VERIFICATION — SERVER SIDE ============================================================

    /// Checks the `tag="gnap"` signature of an incoming request against the key in `client.key`.
    pub fn verify(headers: &HeaderMap, material: &KeyMaterial, req: &SignedRequest) -> Outcome<()> {
        let input = parse_signature_input(&header(headers, "signature-input")?)?
            .into_iter()
            .find(|input| input.param("tag") == Some("gnap"))
            .ok_or_else(|| Errors::security("No signature with tag=\"gnap\""))?;

        if input.param("alg").is_some() {
            return Err(Errors::security(
                "The signature must not carry `alg` (RFC 9635 §7.3.1)",
            ));
        }
        let created = input
            .param("created")
            .and_then(|c| c.parse::<i64>().ok())
            .ok_or_else(|| Errors::security("Signature without a valid `created`"))?;
        check_clock_skew(created)?;

        let keyid = keyid(material)?;
        if input.param("keyid") != Some(keyid.as_str()) {
            return Err(Errors::security(
                "Signature `keyid` does not match the client key",
            ));
        }

        let mut required = vec!["@method", "@target-uri"];
        if !req.body.is_empty() {
            required.push("content-digest");
        }
        if headers.contains_key("authorization") {
            required.push("authorization");
        }
        if let Some(missing) = required
            .iter()
            .find(|c| !input.components.iter().any(|i| i == *c))
        {
            return Err(Errors::security(format!(
                "Signature does not cover `{missing}`"
            )));
        }
        if input.components.iter().any(|c| c == "content-digest") {
            check_digest(&header(headers, "content-digest")?, req.body)?;
        }

        let signature = signature_value(&header(headers, "signature")?, &input.label)?;
        let base = signature_base(&input.components, &input.signature_params, req, headers)?;
        let key_source = material.key_source()?;
        key_source.check_validity()?;
        let public_key = match key_source {
            KeySource::Cert(cert) => cert.public_key()?,
            KeySource::PublicKey(key) => key,
        };
        let alg = verifying_alg(material, &public_key);
        public_key.verify_bytes(base.as_bytes(), &signature, &alg)?;

        if let Some(nonce) = input.param("nonce") {
            check_nonce(&keyid, nonce)?;
        }
        Ok(())
    }
}

fn insert(headers: &mut HeaderMap, name: &'static str, value: &str) -> Outcome<()> {
    let value = HeaderValue::from_str(value)
        .map_err(|e| Errors::parse(format!("Invalid {name} header")).with_source(e))?;
    headers.insert(name, value);
    Ok(())
}

/// A random 32-character nonce.
fn random_nonce_32() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect()
}
