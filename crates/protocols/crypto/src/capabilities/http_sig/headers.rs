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

use base64::{Engine, engine::general_purpose::STANDARD};
use http::HeaderMap;
use sha2::{Digest, Sha256};

use ymir_core::errors::{BadFormat, Errors, Outcome};

/// One signature of `signature-input`: its label, covered components and parameters.
pub(crate) struct SigInput {
    pub(crate) label: String,
    pub(crate) components: Vec<String>,
    /// The inner list with its parameters, as written: the value of `@signature-params`.
    pub(crate) signature_params: String,
    pub(crate) params: Vec<(String, String)>,
}

impl SigInput {
    pub(super) fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

/// The signatures of a `signature-input` dictionary (RFC 9421 §4.1, RFC 8941).
pub(crate) fn parse_signature_input(value: &str) -> Outcome<Vec<SigInput>> {
    let bad = |what: &str| Errors::format(BadFormat::Received, format!("Signature-Input: {what}"));
    let bytes = value.as_bytes();
    let mut at = 0;
    let mut inputs = Vec::new();
    loop {
        while at < bytes.len() && matches!(bytes[at], b' ' | b',') {
            at += 1;
        }
        if at == bytes.len() {
            break;
        }
        let eq = value[at..]
            .find('=')
            .ok_or_else(|| bad("member without `=`"))?
            + at;
        let label = value[at..eq].trim().to_string();
        at = eq + 1;
        if bytes.get(at) != Some(&b'(') {
            return Err(bad("expected an inner list"));
        }
        let start = at;
        at += 1;
        let mut components = Vec::new();
        loop {
            while bytes.get(at) == Some(&b' ') {
                at += 1;
            }
            match bytes.get(at) {
                Some(b')') => {
                    at += 1;
                    break;
                }
                Some(b'"') => {
                    let end = value[at + 1..]
                        .find('"')
                        .ok_or_else(|| bad("unclosed string"))?;
                    components.push(value[at + 1..at + 1 + end].to_string());
                    at += end + 2;
                    if bytes.get(at) == Some(&b';') {
                        return Err(Errors::security("Component parameters are not supported"));
                    }
                }
                _ => return Err(bad("expected a component name")),
            }
        }
        let mut params = Vec::new();
        while bytes.get(at) == Some(&b';') {
            at += 1;
            let key_end = value[at..]
                .find(['=', ';', ','])
                .map_or(value.len(), |e| e + at);
            let key = value[at..key_end].trim().to_string();
            at = key_end;
            let param = match bytes.get(at) {
                Some(b'=') if bytes.get(at + 1) == Some(&b'"') => {
                    let end = value[at + 2..]
                        .find('"')
                        .ok_or_else(|| bad("unclosed string"))?;
                    let quoted = value[at + 2..at + 2 + end].to_string();
                    at += end + 3;
                    quoted
                }
                Some(b'=') => {
                    let end = value[at + 1..]
                        .find([';', ','])
                        .map_or(value.len(), |e| e + at + 1);
                    let bare = value[at + 1..end].trim().to_string();
                    at = end;
                    bare
                }
                _ => "?1".to_string(),
            };
            params.push((key, param));
        }
        let signature_params = value[start..at].trim().to_string();
        inputs.push(SigInput {
            label,
            components,
            signature_params,
            params,
        });
    }
    Ok(inputs)
}

/// The bytes of signature `label` in a `signature` dictionary (`label=:base64:`).
pub(super) fn signature_value(value: &str, label: &str) -> Outcome<Vec<u8>> {
    let encoded = value
        .split(',')
        .filter_map(|member| member.trim().split_once('='))
        .find(|(name, _)| name.trim() == label)
        .map(|(_, encoded)| encoded.trim())
        .ok_or_else(|| Errors::security(format!("No signature `{label}` in Signature")))?;
    let encoded = encoded
        .strip_prefix(':')
        .and_then(|e| e.strip_suffix(':'))
        .ok_or_else(|| Errors::format(BadFormat::Received, "Signature is not a byte sequence"))?;
    STANDARD
        .decode(encoded)
        .map_err(|e| Errors::format(BadFormat::Received, "Signature is not base64").with_source(e))
}

/// Fails unless the `sha-256` member of `content-digest` (RFC 9530) is the body's digest.
pub(super) fn check_digest(value: &str, body: &[u8]) -> Outcome<()> {
    let expected = digest(body);
    let sha256 = value
        .split(',')
        .map(str::trim)
        .find(|member| member.starts_with("sha-256="))
        .ok_or_else(|| Errors::security("Content-Digest has no sha-256"))?;
    if sha256 != expected {
        return Err(Errors::security("Content-Digest does not match the body"));
    }
    Ok(())
}

pub(super) fn header(headers: &HeaderMap, name: &str) -> Outcome<String> {
    headers
        .get(name)
        .ok_or_else(|| Errors::security(format!("Missing required header: {name}")))?
        .to_str()
        .map(str::to_string)
        .map_err(|e| {
            Errors::format(BadFormat::Received, format!("Header {name} is not text")).with_source(e)
        })
}

/// `content-digest` of the body (RFC 9530), SHA-256, as a structured byte sequence.
pub(super) fn digest(body: &[u8]) -> String {
    format!("sha-256=:{}:", STANDARD.encode(Sha256::digest(body)))
}
