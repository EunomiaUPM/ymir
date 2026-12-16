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

use std::time::Duration;

use sha1::{Digest, Sha1};
use x509_parser::prelude::*;
use ymir_cache::TtlMap;
use ymir_core::errors::Outcome;
use ymir_crypto::certs::Certificate;

use super::answer::Answer;
use super::urls::{UrlKind, urls};
use super::{DEFAULT_TTL, MAX_KEPT, RevocationStatus, UNKNOWN_TTL, bad, crl, lasting, now, ocsp};
use crate::fetch::fetch;

/// Asks OCSP responders and reads CRLs, keeping each answer until it expires.
pub struct RevocationChecker {
    /// By issuer key hash and serial: the status, until it holds.
    answers: TtlMap<String, RevocationStatus>,
    /// By URL: the CRL (DER), until its `nextUpdate`.
    crls: TtlMap<String, Vec<u8>>,
}

impl Default for RevocationChecker {
    fn default() -> Self {
        let ttl = Duration::from_secs(DEFAULT_TTL as u64);
        Self {
            answers: TtlMap::new(ttl, MAX_KEPT),
            crls: TtlMap::new(ttl, MAX_KEPT),
        }
    }
}

impl RevocationChecker {
    /// The status of `cert`, issued by `issuer`.
    pub async fn status(&self, cert: &Certificate, issuer: &Certificate) -> RevocationStatus {
        let key = match cache_key(cert, issuer) {
            Ok(key) => key,
            Err(e) => {
                return RevocationStatus::Unknown {
                    why: e.reason().to_string(),
                };
            }
        };
        if let Some(status) = self.answers.get(&key) {
            return status;
        }
        let mut whys = Vec::new();
        for url in urls(cert, UrlKind::Ocsp) {
            match ocsp::ask(cert, issuer, &url).await {
                Ok(answer) => return self.keep(key, answer),
                Err(e) => whys.push(format!("OCSP {url}: {}", e.reason())),
            }
        }
        if !whys.is_empty() {
            tracing::warn!(subject = %cert.subject(), why = %whys.join("; "), "OCSP gave no answer; trying the CRL");
        }
        for url in urls(cert, UrlKind::Crl) {
            match self.crl(cert, issuer, &url).await {
                Ok(answer) => return self.keep(key, answer),
                Err(e) => whys.push(format!("CRL {url}: {}", e.reason())),
            }
        }
        if whys.is_empty() {
            whys.push("it names no OCSP responder and no CRL".to_string());
        }
        let unknown = RevocationStatus::Unknown {
            why: whys.join("; "),
        };
        self.keep(
            key,
            Answer {
                status: unknown,
                until: now() + UNKNOWN_TTL,
            },
        )
    }

    fn keep(&self, key: String, answer: Answer) -> RevocationStatus {
        self.answers
            .insert_for(key, answer.status.clone(), lasting(answer.until));
        answer.status
    }

    /// The CRL at `url` (kept until its `nextUpdate`), checked against `issuer`.
    async fn crl(&self, cert: &Certificate, issuer: &Certificate, url: &str) -> Outcome<Answer> {
        let der = match self.crls.get(url) {
            Some(der) => der,
            None => fetch(url).await?,
        };
        let answer = crl::read(&der, cert, issuer)?;
        self.crls
            .insert_for(url.to_string(), der, lasting(answer.until));
        Ok(answer)
    }
}

fn cache_key(cert: &Certificate, issuer: &Certificate) -> Outcome<String> {
    let (_, leaf) =
        X509Certificate::from_der(cert.der()).map_err(|e| bad("Certificate not readable", e))?;
    let (_, up) =
        X509Certificate::from_der(issuer.der()).map_err(|e| bad("Issuer not readable", e))?;
    let key_hash = Sha1::digest(&up.public_key().subject_public_key.data);
    Ok(format!("{:x}:{}", key_hash, leaf.raw_serial_as_string()))
}
