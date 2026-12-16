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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

//! One OCSP question (RFC 6960) and the checks on its answer.

use http::HeaderMap;
use http::header::{CONTENT_TYPE, HeaderValue};
use sha1::{Digest, Sha1};
use x509_parser::asn1_rs::BitString;
use x509_parser::prelude::*;
use x509_parser::verify::verify_signature;
use ymir_core::client::{ClientTrait, HttpBody, http_client};
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::certs::Certificate;

use super::answer::Answer;
use super::der::{Tlv, der, oid_string};
use super::{DEFAULT_TTL, RevocationStatus, SKEW, bad, now};

const OCSP_BASIC: &str = "1.3.6.1.5.5.7.48.1.1";
const OCSP_SIGNING: &str = "1.3.6.1.5.5.7.3.9";

/// Asks `url` about `cert` (a SHA-1 CertID, the one responders take) and checks the answer.
pub(super) async fn ask(cert: &Certificate, issuer: &Certificate, url: &str) -> Outcome<Answer> {
    let (_, leaf) =
        X509Certificate::from_der(cert.der()).map_err(|e| bad("Certificate not readable", e))?;
    let (_, up) =
        X509Certificate::from_der(issuer.der()).map_err(|e| bad("Issuer not readable", e))?;
    // OCSPRequest { TBSRequest { requestList { Request { CertID } } } }
    let cert_id = der(0x30, &cert_id(&leaf, &up));
    let request = der(0x30, &der(0x30, &der(0x30, &der(0x30, &cert_id))));
    let mut headers = HeaderMap::new();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/ocsp-request"),
    );
    let response = http_client()
        .post(url, Some(headers), HttpBody::Bytes(request))
        .await?;
    if !response.status().is_success() {
        return Err(Errors::read(url, format!("answered {}", response.status())));
    }
    let body = response
        .bytes()
        .await
        .map_err(|e| Errors::read(url, "not read").with_source(e))?;
    read_response(&body, &leaf, &up)
}

/// CertID ::= SEQUENCE { hashAlgorithm, issuerNameHash, issuerKeyHash, serialNumber }.
fn cert_id(leaf: &X509Certificate, up: &X509Certificate) -> Vec<u8> {
    let sha1_alg = der(
        0x30,
        &[
            &der(0x06, &[0x2B, 0x0E, 0x03, 0x02, 0x1A])[..],
            &[0x05, 0x00],
        ]
        .concat(),
    );
    let name_hash = Sha1::digest(leaf.issuer().as_raw());
    [
        sha1_alg,
        der(0x04, &name_hash),
        der(0x04, &issuer_key_hash(up)),
        der(0x02, leaf.raw_serial()),
    ]
    .concat()
}

fn issuer_key_hash(up: &X509Certificate) -> Vec<u8> {
    Sha1::digest(&up.public_key().subject_public_key.data).to_vec()
}

fn malformed() -> Errors {
    Errors::read("ocsp", "malformed OCSP response")
}

/// OCSPResponse → BasicOCSPResponse: its signer, then the single response for this certificate.
fn read_response(body: &[u8], leaf: &X509Certificate, up: &X509Certificate) -> Outcome<Answer> {
    let outer = Tlv::read(body).ok_or_else(malformed)?;
    let status = Tlv::read(outer.content).ok_or_else(malformed)?;
    if status.content != [0] {
        return Err(Errors::read(
            "ocsp",
            format!("responder status {:?}", status.content),
        ));
    }
    let bytes = Tlv::read(status.rest).ok_or_else(malformed)?; // [0] responseBytes
    let bytes = Tlv::read(bytes.content).ok_or_else(malformed)?; // SEQUENCE
    let kind = Tlv::read(bytes.content).ok_or_else(malformed)?;
    if oid_string(kind.content) != OCSP_BASIC {
        return Err(Errors::read("ocsp", "not a basic OCSP response"));
    }
    let basic = Tlv::read(kind.rest).ok_or_else(malformed)?; // OCTET STRING
    let basic = Tlv::read(basic.content).ok_or_else(malformed)?; // BasicOCSPResponse
    let tbs = Tlv::read(basic.content).ok_or_else(malformed)?;
    let alg = Tlv::read(tbs.rest).ok_or_else(malformed)?;
    let sig = Tlv::read(alg.rest).ok_or_else(malformed)?;
    check_signer(&tbs, &alg, &sig, up)?;
    single_response(tbs.content, leaf, up)
}

/// Signed by the issuer, or by a responder it delegated (in `certs`, after the signature).
fn check_signer(tbs: &Tlv, alg: &Tlv, sig: &Tlv, up: &X509Certificate) -> Outcome<()> {
    let (_, alg) = AlgorithmIdentifier::from_der(alg.raw).map_err(|_| malformed())?;
    let (_, signature) = BitString::from_der(sig.raw).map_err(|_| malformed())?;
    let signed_with =
        |spki: &SubjectPublicKeyInfo| verify_signature(spki, &alg, &signature, tbs.raw).is_ok();
    if signed_with(up.public_key()) {
        return Ok(());
    }
    if !sig.rest.is_empty() {
        // certs [0] EXPLICIT SEQUENCE OF Certificate
        let certs = Tlv::read(sig.rest).ok_or_else(malformed)?;
        let mut list = Tlv::read(certs.content).ok_or_else(malformed)?.content;
        while let Some(item) = Tlv::read(list) {
            if let Ok((_, responder)) = X509Certificate::from_der(item.raw)
                && delegated(&responder, up)
                && signed_with(responder.public_key())
            {
                return Ok(());
            }
            list = item.rest;
        }
    }
    Err(Errors::security(
        "OCSP response not signed by the issuer or its responder",
    ))
}

/// A responder certificate the issuer signed for OCSPSigning, valid now.
fn delegated(responder: &X509Certificate, up: &X509Certificate) -> bool {
    let signed = responder.verify_signature(Some(up.public_key())).is_ok();
    let for_ocsp = responder
        .extended_key_usage()
        .ok()
        .flatten()
        .is_some_and(|eku| {
            eku.value.ocsp_signing
                || eku
                    .value
                    .other
                    .iter()
                    .any(|o| o.to_id_string() == OCSP_SIGNING)
        });
    signed && for_ocsp && responder.validity().is_valid()
}

/// ResponseData: [0] version?, responderID, producedAt, responses, [1] extensions?; the one of
/// its responses about `leaf`.
fn single_response(tbs: &[u8], leaf: &X509Certificate, up: &X509Certificate) -> Outcome<Answer> {
    let mut fields = tbs;
    let mut responses = None;
    while let Some(field) = Tlv::read(fields) {
        if field.tag == 0x30 {
            responses = Some(field.content);
            break;
        }
        fields = field.rest;
    }
    let mut list = responses.ok_or_else(malformed)?;
    let key_hash = issuer_key_hash(up);
    while let Some(single) = Tlv::read(list) {
        if let Some(found) = read_single(single.content, &key_hash, leaf.raw_serial()) {
            return found;
        }
        list = single.rest;
    }
    Err(Errors::read(
        "ocsp",
        "the response says nothing of this certificate",
    ))
}

/// SingleResponse ::= SEQUENCE { certID, certStatus, thisUpdate, [0] nextUpdate?, … }, if it is
/// about this issuer key and serial; refused when not current (an old answer replayed, or one
/// from the future). Without `nextUpdate`, `thisUpdate` must be at most an hour old.
fn read_single(single: &[u8], key_hash: &[u8], serial: &[u8]) -> Option<Outcome<Answer>> {
    let id = Tlv::read(single)?;
    let hash_alg = Tlv::read(id.content)?;
    let name_hash = Tlv::read(hash_alg.rest)?;
    let id_key_hash = Tlv::read(name_hash.rest)?;
    let id_serial = Tlv::read(id_key_hash.rest)?;
    if id_key_hash.content != key_hash || id_serial.content != serial {
        return None;
    }
    let status = Tlv::read(id.rest)?;
    let this = Tlv::read(status.rest)?;
    let this_update = ASN1Time::from_der(this.raw)
        .ok()
        .map(|(_, t)| t.timestamp());
    let next = Tlv::read(this.rest)
        .filter(|field| field.tag == 0xA0)
        .and_then(|field| {
            ASN1Time::from_der(field.content)
                .ok()
                .map(|(_, t)| t.timestamp())
        });
    if this_update.is_none_or(|t| t > now() + SKEW) {
        return Some(Err(Errors::security(
            "OCSP answer without a current thisUpdate",
        )));
    }
    if next.is_some_and(|t| t < now() - SKEW) {
        return Some(Err(Errors::security(
            "OCSP answer out of date: its nextUpdate has passed",
        )));
    }
    if next.is_none() && this_update.is_some_and(|t| t < now() - DEFAULT_TTL - SKEW) {
        return Some(Err(Errors::security(
            "OCSP answer without nextUpdate and over an hour old",
        )));
    }
    let until = next.unwrap_or(now() + DEFAULT_TTL);
    let status = match status.tag {
        0x80 => RevocationStatus::Good {
            source: "ocsp",
            until: next,
        },
        0xA1 => RevocationStatus::Revoked {
            source: "ocsp",
            at: Tlv::read(status.content)
                .and_then(|t| ASN1Time::from_der(t.raw).ok().map(|(_, t)| t.timestamp())),
        },
        _ => RevocationStatus::Unknown {
            why: "the responder does not know it".to_string(),
        },
    };
    Some(Ok(Answer { status, until }))
}
