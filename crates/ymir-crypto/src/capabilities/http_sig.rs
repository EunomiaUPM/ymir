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

use std::str::FromStr;

use chrono::Utc;
use http::{HeaderMap, HeaderValue};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

use rand::Rng;
use rand::distributions::Alphanumeric;
use sha2::{Digest, Sha256};

use ymir_core::errors::{Errors, Outcome};
use crate::keys::{Alg, KeySource, PrivateKey};

const MAX_CLOCK_SKEW_SECS: u64 = 30;

/// The request a signature covers: shared by signing and verifying.
pub struct SignedRequest<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub body: &'a [u8],
}

/// The key that signs, and the algorithm (by default, the key's own).
pub struct HttpSigKey<'a> {
    pub source: &'a KeySource,
    pub key: &'a PrivateKey,
    pub alg: Option<Alg>,
}

/// The parameters of `signature-input`.
struct SigParams<'a> {
    created: u64,
    key_id: &'a str,
    nonce: &'a str,
    alg: &'a Alg,
}

/// HTTP Message Signatures (RFC 9421) as GNAP uses them: signs outgoing requests and checks
/// incoming ones.
pub struct HttpSig;

impl HttpSig {
    // ===== SIGNING — CLIENT SIDE =================================================================

    /// The signature headers of an outgoing request (`content-digest`, `signature-input`…).
    pub fn build(
        key: &HttpSigKey,
        req: &SignedRequest,
        content_type: &str,
        authorization: Option<&str>,
    ) -> Outcome<HeaderMap> {
        let alg = key.alg.clone().unwrap_or(key.key.alg());
        let key_id = key.source.thumbprint()?;
        let nonce = random_nonce_32();
        let params = SigParams {
            created: unix_now(),
            key_id: &key_id,
            nonce: &nonce,
            alg: &alg,
        };

        let (signature_base, sig_params) =
            Self::build_signature_base(req, content_type, authorization, &params);

        let signature_bytes = key.key.sign_bytes(signature_base.as_bytes(), alg.clone())?;
        let signature_b64 = URL_SAFE_NO_PAD.encode(&signature_bytes);

        let values = [
            ("content-digest", digest(req.body)),
            ("content-length", req.body.len().to_string()),
            ("content-type", content_type.to_string()),
            ("signature-input", format!("sig1={sig_params}")),
            ("signature", format!("sig1=:{signature_b64}:")),
        ];
        let mut headers = HeaderMap::new();
        for (name, value) in values {
            let value = HeaderValue::from_str(&value)
                .map_err(|e| Errors::parse(format!("Invalid {name} header")).with_source(e))?;
            headers.insert(name, value);
        }

        Ok(headers)
    }

    // ===== VERIFICATION — SERVER SIDE ============================================================

    /// Checks the signature of an incoming request against `key_source`.
    pub fn verify(headers: &HeaderMap, key_source: &KeySource, req: &SignedRequest) -> Outcome<()> {
        let signature_input = Self::extract_header(headers, "signature-input")?;
        let signature_header = Self::extract_header(headers, "signature")?;
        let content_digest = Self::extract_header(headers, "content-digest")?;
        let content_type = Self::extract_header(headers, "content-type")?;

        key_source.check_validity()?;

        if !signature_input.contains("tag=\"gnap\"") {
            return Err(Errors::security(
                "Missing required tag=\"gnap\" in Signature-Input",
            ));
        }

        if content_digest != digest(req.body) {
            return Err(Errors::security(
                "Content-Digest mismatch — body may have been tampered",
            ));
        }

        let created = Self::extract_sig_param(&signature_input, "created")?
            .parse::<u64>()
            .map_err(|_| {
                Errors::security("Invalid `created` timestamp in Signature-Input")
            })?;

        check_clock_skew(created)?;

        let keyid_in_sig = Self::extract_sig_param(&signature_input, "keyid")?;
        let thumbprint = key_source.thumbprint()?;

        if keyid_in_sig != thumbprint {
            return Err(Errors::security(
                "keyid in Signature-Input does not match thumbprint of declared certificate",
            ));
        }

        let signature_value = Self::extract_sig_value(&signature_header)?;
        let signature_bytes = URL_SAFE_NO_PAD
            .decode(signature_value)
            .map_err(|e| Errors::security("Failed to decode signature value").with_source(e))?;

        let authorization = if signature_input.contains("\"authorization\"") {
            headers.get("authorization").and_then(|v| v.to_str().ok())
        } else {
            None
        };

        let nonce = Self::extract_sig_param(&signature_input, "nonce").unwrap_or_default();
        let alg_str = Self::extract_sig_param(&signature_input, "alg")?;
        let Ok(alg) = Alg::from_str(&alg_str);
        let params = SigParams {
            created,
            key_id: &keyid_in_sig,
            nonce: &nonce,
            alg: &alg,
        };

        let (reconstructed_base, _) =
            Self::build_signature_base(req, &content_type, authorization, &params);

        key_source.verify_bytes(reconstructed_base.as_bytes(), &signature_bytes, &alg)
    }

    // ===== INTERNALS =============================================================================

    /// The signature base (RFC 9421 §2.5) and the `signature-input` parameters.
    fn build_signature_base(
        req: &SignedRequest,
        content_type: &str,
        authorization: Option<&str>,
        params: &SigParams,
    ) -> (String, String) {
        let mut components: Vec<&str> = vec![
            "@method",
            "@target-uri",
            "content-digest",
            "content-length",
            "content-type",
        ];

        if authorization.is_some() {
            components.push("authorization");
        }

        let component_list = components
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(" ");

        let SigParams { created, key_id, nonce, alg } = params;
        let sig_params = format!(
            "({component_list})\
            ;created={created}\
            ;keyid=\"{key_id}\"\
            ;nonce=\"{nonce}\"\
            ;alg=\"{alg}\"\
            ;tag=\"gnap\""
        );

        let mut lines = vec![
            format!("\"@method\": {}", req.method.to_uppercase()),
            format!("\"@target-uri\": {}", req.url),
            format!("\"content-digest\": {}", digest(req.body)),
            format!("\"content-length\": {}", req.body.len()),
            format!("\"content-type\": {content_type}"),
        ];

        if let Some(auth) = authorization {
            lines.push(format!("\"authorization\": {auth}"));
        }

        lines.push(format!("\"@signature-params\": {sig_params}"));

        (lines.join("\n"), sig_params)
    }

    /// A required header, as text.
    fn extract_header(headers: &HeaderMap, name: &str) -> Outcome<String> {
        headers
            .get(name)
            .ok_or_else(|| Errors::security(format!("Missing required header: {name}")))?
            .to_str()
            .map(|s| s.to_string())
            .map_err(|e| {
                Errors::security(
                    format!("Header {name} contains invalid UTF-8"),
                ).with_source(e)
            })
    }

    /// A parameter of `signature-input`, quoted or not.
    fn extract_sig_param(signature_input: &str, param: &str) -> Outcome<String> {
        let quoted_pattern = format!("{param}=\"");
        if let Some(start) = signature_input.find(&quoted_pattern) {
            let rest = &signature_input[start + quoted_pattern.len()..];
            if let Some(end) = rest.find('"') {
                return Ok(rest[..end].to_string());
            }
        }

        let plain_pattern = format!("{param}=");
        if let Some(start) = signature_input.find(&plain_pattern) {
            let rest = &signature_input[start + plain_pattern.len()..];
            let end = rest
                .find([';', ',', ')', ' '])
                .unwrap_or(rest.len());
            return Ok(rest[..end].to_string());
        }

        Err(Errors::security(
            format!("Parameter `{param}` not found in Signature-Input"),
        ))
    }

    /// The value of `sig1=:<value>:`.
    fn extract_sig_value(signature_header: &str) -> Outcome<&str> {
        let start = signature_header.find("=:").ok_or_else(|| {
            Errors::security("Malformed Signature header — expected sig1=:<value>:")
        })?;

        let rest = &signature_header[start + 2..];

        let end = rest.rfind(':').ok_or_else(|| {
            Errors::security("Malformed Signature header — missing closing ':'")
        })?;

        Ok(&rest[..end])
    }
}

// ===== HELPERS ===================================================================================

/// Seconds since the Unix epoch.
fn unix_now() -> u64 {
    Utc::now().timestamp().try_into().unwrap_or_default()
}

/// A random 32-character nonce.
fn random_nonce_32() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect()
}

/// `content-digest` of the body (RFC 9530), SHA-256.
fn digest(body: &[u8]) -> String {
    let hash = Sha256::digest(body);
    format!("sha-256=:{}:", URL_SAFE_NO_PAD.encode(hash))
}

/// Fails if `created` is in the future or older than [`MAX_CLOCK_SKEW_SECS`].
fn check_clock_skew(created: u64) -> Outcome<()> {
    let now = unix_now();
    if now < created || now - created > MAX_CLOCK_SKEW_SECS {
        return Err(Errors::security(
            format!(
                "Signature timestamp out of acceptable range \
                 (created={created}, now={now}, max_skew={MAX_CLOCK_SKEW_SECS}s)"
            ),
        ));
    }
    Ok(())
}
