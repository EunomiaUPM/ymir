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

//! Whether a certificate is revoked: OCSP first (RFC 6960, the responder its AIA gives), its CRL
//! when OCSP gives no answer (the distribution point it gives). Answers are kept until their
//! `nextUpdate` (an hour without one); "not known", a minute.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use http::HeaderMap;
use http::header::{CONTENT_TYPE, HeaderValue};
use sha1::{Digest, Sha1};
use x509_parser::asn1_rs::BitString;
use x509_parser::prelude::*;
use x509_parser::verify::verify_signature;
use ymir_core::client::ClientTrait;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::http::HttpBody;
use ymir_core::utils::http_client;
use ymir_crypto::keys::Certificate;

const OCSP_ACCESS: &str = "1.3.6.1.5.5.7.48.1";
const OCSP_BASIC: &str = "1.3.6.1.5.5.7.48.1.1";
const OCSP_SIGNING: &str = "1.3.6.1.5.5.7.3.9";
/// How long an OCSP answer without `nextUpdate` is kept.
const DEFAULT_TTL: i64 = 3600;
/// How long "not known" is kept, so that a responder that is down does not slow every request.
const UNKNOWN_TTL: i64 = 60;
/// Clock difference allowed with a responder or a CRL issuer.
const SKEW: i64 = 300;

/// What the issuer says of a certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RevocationStatus {
    /// Not revoked, by `source` (`ocsp` or `crl`), until `until` (Unix time) at least.
    Good { source: &'static str, until: Option<i64> },
    Revoked { source: &'static str, at: Option<i64> },
    /// Not known: no responder or CRL, or none answered.
    Unknown { why: String },
}

/// Asks OCSP responders and reads CRLs, keeping each answer until it expires.
#[derive(Default)]
pub struct RevocationChecker {
    /// By issuer key hash and serial: the status and until when it holds.
    answers: Mutex<HashMap<String, (RevocationStatus, i64)>>,
    /// By URL: the CRL (DER) and its `nextUpdate`.
    crls: Mutex<HashMap<String, (Vec<u8>, i64)>>,
}

impl RevocationChecker {
    /// The status of `cert`, issued by `issuer`.
    pub async fn status(&self, cert: &Certificate, issuer: &Certificate) -> RevocationStatus {
        let key = match cache_key(cert, issuer) {
            Ok(key) => key,
            Err(e) => return RevocationStatus::Unknown { why: e.reason().to_string() },
        };
        if let Some((status, until)) = self.answers.lock().ok().and_then(|a| a.get(&key).cloned()) {
            if until > now() {
                return status;
            }
        }
        let mut whys = Vec::new();
        for url in urls(cert, Urls::Ocsp) {
            match ocsp(cert, issuer, &url).await {
                Ok((status, until)) => return self.keep(key, status, until),
                Err(e) => whys.push(format!("OCSP {url}: {}", e.reason())),
            }
        }
        if !whys.is_empty() {
            tracing::warn!(subject = %cert.subject(), why = %whys.join("; "), "OCSP gave no answer; trying the CRL");
        }
        for url in urls(cert, Urls::Crl) {
            match self.crl(cert, issuer, &url).await {
                Ok((status, until)) => return self.keep(key, status, until),
                Err(e) => whys.push(format!("CRL {url}: {}", e.reason())),
            }
        }
        if whys.is_empty() {
            whys.push("it names no OCSP responder and no CRL".to_string());
        }
        self.keep(key, RevocationStatus::Unknown { why: whys.join("; ") }, now() + UNKNOWN_TTL)
    }

    fn keep(&self, key: String, status: RevocationStatus, until: i64) -> RevocationStatus {
        if let Ok(mut answers) = self.answers.lock() {
            answers.insert(key, (status.clone(), until));
        }
        status
    }

    /// The CRL at `url` (kept until its `nextUpdate`), checked against `issuer`.
    async fn crl(&self, cert: &Certificate, issuer: &Certificate, url: &str) -> Outcome<(RevocationStatus, i64)> {
        let kept = self.crls.lock().ok().and_then(|c| c.get(url).cloned()).filter(|(_, next)| *next > now());
        let der = match kept {
            Some((der, _)) => der,
            None => fetch(url).await?,
        };
        let (_, crl) = CertificateRevocationList::from_der(&der).map_err(|e| bad("CRL not readable", e))?;
        let (_, up) = X509Certificate::from_der(issuer.der()).map_err(|e| bad("Issuer not readable", e))?;
        crl.verify_signature(up.public_key()).map_err(|e| bad("CRL not signed by the issuer", e))?;
        if crl.last_update().timestamp() > now() + SKEW {
            return Err(Errors::security("CRL issued in the future", None));
        }
        if crl.next_update().is_some_and(|t| t.timestamp() < now() - SKEW) {
            return Err(Errors::security("CRL out of date: its nextUpdate has passed", None));
        }
        let next = crl.next_update().map(|t| t.timestamp()).unwrap_or(now() + DEFAULT_TTL);
        if let Ok(mut crls) = self.crls.lock() {
            crls.insert(url.to_string(), (der.clone(), next));
        }
        let (_, leaf) = X509Certificate::from_der(cert.der()).map_err(|e| bad("Certificate not readable", e))?;
        let revoked = crl.iter_revoked_certificates().find(|r| r.raw_serial() == leaf.raw_serial());
        let status = match revoked {
            Some(r) => RevocationStatus::Revoked { source: "crl", at: Some(r.revocation_date.timestamp()) },
            None => RevocationStatus::Good { source: "crl", until: Some(next) },
        };
        Ok((status, next))
    }
}

enum Urls {
    Ocsp,
    Crl,
}

/// The HTTP URLs of its OCSP responders (AIA) or of its CRLs (distribution points).
fn urls(cert: &Certificate, which: Urls) -> Vec<String> {
    let Ok((_, c)) = X509Certificate::from_der(cert.der()) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for ext in c.iter_extensions() {
        match (ext.parsed_extension(), &which) {
            (ParsedExtension::AuthorityInfoAccess(aia), Urls::Ocsp) => {
                for desc in &aia.accessdescs {
                    if let (true, GeneralName::URI(uri)) =
                        (desc.access_method.to_id_string() == OCSP_ACCESS, &desc.access_location)
                    {
                        found.push(uri.to_string());
                    }
                }
            }
            (ParsedExtension::CRLDistributionPoints(points), Urls::Crl) => {
                for point in points.iter() {
                    if let Some(DistributionPointName::FullName(names)) = &point.distribution_point {
                        for name in names {
                            if let GeneralName::URI(uri) = name {
                                found.push(uri.to_string());
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    found.retain(|u| u.starts_with("http://") || u.starts_with("https://"));
    found
}

/// Asks `url` about `cert` (a SHA-1 CertID, the one responders take) and checks the answer.
async fn ocsp(cert: &Certificate, issuer: &Certificate, url: &str) -> Outcome<(RevocationStatus, i64)> {
    let (_, leaf) = X509Certificate::from_der(cert.der()).map_err(|e| bad("Certificate not readable", e))?;
    let (_, up) = X509Certificate::from_der(issuer.der()).map_err(|e| bad("Issuer not readable", e))?;
    // OCSPRequest { TBSRequest { requestList { Request { CertID } } } }
    let cert_id = der(0x30, &cert_id(&leaf, &up));
    let request = der(0x30, &der(0x30, &der(0x30, &der(0x30, &cert_id))));
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/ocsp-request"));
    let response = http_client().post(url, Some(headers), HttpBody::Bytes(request)).await?;
    if !response.status().is_success() {
        return Err(Errors::read(url, format!("answered {}", response.status()), None));
    }
    let body = response.bytes().await.map_err(|e| Errors::read(url, "not read", Some(Box::new(e))))?;
    read_ocsp_response(&body, &leaf, &up)
}

/// CertID ::= SEQUENCE { hashAlgorithm, issuerNameHash, issuerKeyHash, serialNumber }.
fn cert_id(leaf: &X509Certificate, up: &X509Certificate) -> Vec<u8> {
    let sha1_alg = der(0x30, &[&der(0x06, &[0x2B, 0x0E, 0x03, 0x02, 0x1A])[..], &[0x05, 0x00]].concat());
    let name_hash = Sha1::digest(leaf.issuer().as_raw());
    let key_hash = Sha1::digest(&up.public_key().subject_public_key.data);
    [sha1_alg, der(0x04, &name_hash), der(0x04, &key_hash), der(0x02, leaf.raw_serial())].concat()
}

/// OCSPResponse → BasicOCSPResponse: its signature (by the issuer, or by a responder the issuer
/// signed with OCSPSigning) and the single response for this serial.
fn read_ocsp_response(body: &[u8], leaf: &X509Certificate, up: &X509Certificate) -> Outcome<(RevocationStatus, i64)> {
    let malformed = || Errors::read("ocsp", "malformed OCSP response", None);
    let (_, outer, _, _) = tlv(body).ok_or_else(malformed)?;
    let (_, status, _, rest) = tlv(outer).ok_or_else(malformed)?;
    if status != [0] {
        return Err(Errors::read("ocsp", format!("responder status {status:?}"), None));
    }
    let (_, bytes, _, _) = tlv(rest).ok_or_else(malformed)?; // [0] responseBytes
    let (_, bytes, _, _) = tlv(bytes).ok_or_else(malformed)?; // SEQUENCE
    let (_, kind, _, rest) = tlv(bytes).ok_or_else(malformed)?;
    if oid_string(kind) != OCSP_BASIC {
        return Err(Errors::read("ocsp", "not a basic OCSP response", None));
    }
    let (_, basic, _, _) = tlv(rest).ok_or_else(malformed)?; // OCTET STRING
    let (_, basic, _, _) = tlv(basic).ok_or_else(malformed)?; // BasicOCSPResponse
    let (_, tbs, tbs_raw, rest) = tlv(basic).ok_or_else(malformed)?;
    let (_, _, alg_raw, rest) = tlv(rest).ok_or_else(malformed)?;
    let (_, _, sig_raw, rest) = tlv(rest).ok_or_else(malformed)?;

    let (_, alg) = AlgorithmIdentifier::from_der(alg_raw).map_err(|_| malformed())?;
    let (_, sig) = BitString::from_der(sig_raw).map_err(|_| malformed())?;
    let signer_ok = |spki: &SubjectPublicKeyInfo| verify_signature(spki, &alg, &sig, tbs_raw).is_ok();
    let mut signed = signer_ok(up.public_key());
    if !signed && !rest.is_empty() {
        // certs [0] EXPLICIT SEQUENCE OF Certificate: a responder delegated by the issuer.
        let (_, certs, _, _) = tlv(rest).ok_or_else(malformed)?;
        let (_, mut certs, _, _) = tlv(certs).ok_or_else(malformed)?;
        while let Some((_, _, raw, next)) = tlv(certs) {
            if let Ok((_, responder)) = X509Certificate::from_der(raw) {
                let delegated = responder.verify_signature(Some(up.public_key())).is_ok()
                    && responder
                        .extended_key_usage()
                        .ok()
                        .flatten()
                        .is_some_and(|eku| eku.value.ocsp_signing || eku.value.other.iter().any(|o| o.to_id_string() == OCSP_SIGNING));
                if delegated && signer_ok(responder.public_key()) {
                    signed = true;
                    break;
                }
            }
            certs = next;
        }
    }
    if !signed {
        return Err(Errors::security("OCSP response not signed by the issuer or its responder", None));
    }

    // ResponseData: [0] version?, responderID, producedAt, responses, [1] extensions?
    let mut fields = tbs;
    let mut parts = Vec::new();
    while let Some((tag, content, _, next)) = tlv(fields) {
        parts.push((tag, content));
        fields = next;
    }
    let responses = parts.iter().find(|(tag, _)| *tag == 0x30).map(|(_, c)| *c).ok_or_else(malformed)?;
    let mut list = responses;
    while let Some((_, single, _, next)) = tlv(list) {
        if let Some(found) = read_single(single, leaf.raw_serial()) {
            return found;
        }
        list = next;
    }
    Err(Errors::read("ocsp", "the response says nothing of this certificate", None))
}

/// SingleResponse ::= SEQUENCE { certID, certStatus, thisUpdate, [0] nextUpdate?, … }, if it is
/// about `serial`; refused when not current (an old answer replayed, or one from the future).
fn read_single(single: &[u8], serial: &[u8]) -> Option<Outcome<(RevocationStatus, i64)>> {
    let (_, id, _, rest) = tlv(single)?;
    let (_, _, _, id_rest) = tlv(id)?; // hashAlgorithm
    let (_, _, _, id_rest) = tlv(id_rest)?; // issuerNameHash
    let (_, _, _, id_rest) = tlv(id_rest)?; // issuerKeyHash
    let (_, id_serial, _, _) = tlv(id_rest)?;
    if id_serial != serial {
        return None;
    }
    let (status_tag, status, _, rest) = tlv(rest)?;
    let (_, _, this_raw, rest) = tlv(rest)?;
    let this_update = ASN1Time::from_der(this_raw).ok().map(|(_, t)| t.timestamp());
    let next = tlv(rest)
        .filter(|(tag, ..)| *tag == 0xA0)
        .and_then(|(_, explicit, ..)| ASN1Time::from_der(explicit).ok().map(|(_, t)| t.timestamp()));
    if this_update.is_none_or(|t| t > now() + SKEW) {
        return Some(Err(Errors::security("OCSP answer without a current thisUpdate", None)));
    }
    if next.is_some_and(|t| t < now() - SKEW) {
        return Some(Err(Errors::security("OCSP answer out of date: its nextUpdate has passed", None)));
    }
    let until = next.unwrap_or(now() + DEFAULT_TTL);
    let status = match status_tag {
        0x80 => RevocationStatus::Good { source: "ocsp", until: next },
        0xA1 => RevocationStatus::Revoked {
            source: "ocsp",
            at: tlv(status).and_then(|(_, _, raw, _)| ASN1Time::from_der(raw).ok().map(|(_, t)| t.timestamp())),
        },
        _ => RevocationStatus::Unknown { why: "the responder does not know it".to_string() },
    };
    Some(Ok((status, until)))
}

fn cache_key(cert: &Certificate, issuer: &Certificate) -> Outcome<String> {
    let (_, leaf) = X509Certificate::from_der(cert.der()).map_err(|e| bad("Certificate not readable", e))?;
    let (_, up) = X509Certificate::from_der(issuer.der()).map_err(|e| bad("Issuer not readable", e))?;
    let key_hash = Sha1::digest(&up.public_key().subject_public_key.data);
    Ok(format!("{:x}:{}", key_hash, leaf.raw_serial_as_string()))
}

async fn fetch(url: &str) -> Outcome<Vec<u8>> {
    let response = http_client().get(url, None).await?;
    if !response.status().is_success() {
        return Err(Errors::read(url, format!("answered {}", response.status()), None));
    }
    let body = response.bytes().await.map_err(|e| Errors::read(url, "not read", Some(Box::new(e))))?;
    Ok(body.to_vec())
}

/// One DER element: its tag, content, the whole element and what follows it.
fn tlv(input: &[u8]) -> Option<(u8, &[u8], &[u8], &[u8])> {
    let (&tag, rest) = input.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (len, rest) = if first < 0x80 {
        (first as usize, rest)
    } else {
        let n = (first & 0x7F) as usize;
        if n == 0 || n > 4 || rest.len() < n {
            return None;
        }
        (rest[..n].iter().fold(0usize, |acc, b| (acc << 8) | *b as usize), &rest[n..])
    };
    if rest.len() < len {
        return None;
    }
    let header = input.len() - rest.len();
    Some((tag, &rest[..len], &input[..header + len], &rest[len..]))
}

/// A DER element of `tag` holding `content`.
fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let len = content.len();
    let mut out = vec![tag];
    if len < 0x80 {
        out.push(len as u8);
    } else {
        let bytes: Vec<u8> = len.to_be_bytes().into_iter().skip_while(|b| *b == 0).collect();
        out.push(0x80 | bytes.len() as u8);
        out.extend(bytes);
    }
    out.extend_from_slice(content);
    out
}

fn oid_string(content: &[u8]) -> String {
    x509_parser::der_parser::oid::Oid::new(content.into()).to_id_string()
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn bad<E: std::error::Error + Send + Sync + 'static>(why: &str, e: E) -> Errors {
    Errors::read("revocation", why, Some(Box::new(e)))
}
