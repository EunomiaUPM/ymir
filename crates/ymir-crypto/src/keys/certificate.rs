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

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};
use x509_parser::pem::{parse_x509_pem, Pem};
use x509_parser::prelude::*;

use crate::keys::PublicKey;
use ymir_core::errors::{BadFormat, Errors, Outcome};

/// Subject attributes read from certificates.
pub mod oid {
    pub const COUNTRY: &str = "2.5.4.6";
    /// ETSI EN 319 412-1 legal person identifier, e.g. `VATES-B12345678`.
    pub const ORGANIZATION_IDENTIFIER: &str = "2.5.4.97";
    /// The QCStatements extension (RFC 3739; ETSI EN 319 412-5).
    pub const QC_STATEMENTS: &str = "1.3.6.1.5.5.7.1.3";
    /// QcCompliance: an EU qualified certificate.
    pub const QC_COMPLIANCE: &str = "0.4.0.1862.1.1";
    /// QcSSCD: its private key is in a qualified creation device.
    pub const QC_SSCD: &str = "0.4.0.1862.1.4";
    /// QcType, followed by `esign`, `eseal` or `web`.
    pub const QC_TYPE: &str = "0.4.0.1862.1.6";
    pub const QC_TYPE_ESIGN: &str = "0.4.0.1862.1.6.1";
    pub const QC_TYPE_ESEAL: &str = "0.4.0.1862.1.6.2";
    pub const QC_TYPE_WEB: &str = "0.4.0.1862.1.6.3";
    /// ETSI EN 319 411-2 policies of a qualified certificate for a legal person (QCP-l, QCP-l-qscd).
    pub const QCP_LEGAL: [&str; 2] = ["0.4.0.194112.1.1", "0.4.0.194112.1.3"];
    /// The same for a natural person (QCP-n, QCP-n-qscd).
    pub const QCP_NATURAL: [&str; 2] = ["0.4.0.194112.1.0", "0.4.0.194112.1.2"];
}

/// What a certificate declares about itself: its QCStatements and its policies.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CertProfile {
    /// QcCompliance: an EU qualified certificate.
    pub qualified: bool,
    /// QcSSCD: its key is in a qualified creation device.
    pub qscd: bool,
    /// QcType: `esign` (natural person), `eseal` (legal person), `web`.
    pub qc_types: Vec<String>,
    /// Policy OIDs, dotted.
    pub policies: Vec<String>,
}

impl CertProfile {
    /// Issued to a legal person (seal, or a QCP-l policy).
    pub fn for_legal_person(&self) -> bool {
        self.qc_types.iter().any(|t| t == "eseal") || self.policies.iter().any(|p| oid::QCP_LEGAL.contains(&p.as_str()))
    }

    /// Issued to a natural person (QCP-n policy), a representative of an organisation included.
    pub fn for_natural_person(&self) -> bool {
        self.policies.iter().any(|p| oid::QCP_NATURAL.contains(&p.as_str()))
    }
}

#[derive(Clone)]
pub struct Certificate {
    der: Vec<u8>,
}

impl Certificate {
    pub fn try_from_der(der: &[u8]) -> Outcome<Self> {
        X509Certificate::from_der(der)
            .map_err(|e| Errors::parse("Invalid certificate structure").with_source(e))?;
        Ok(Self { der: der.to_vec() })
    }

    pub fn try_from_pem(cert_pem: &str) -> Outcome<Self> {
        let normalized = normalize_pem(cert_pem);
        let (_, pem) = parse_x509_pem(normalized.as_bytes())
            .map_err(|e| Errors::parse("Failed to parse certificate PEM").with_source(e))?;
        Self::try_from_der(&pem.contents)
    }

    /// From an `x5c` entry: standard base64 of the DER.
    pub fn try_from_x5c(x5c: &str) -> Outcome<Self> {
        let der = STANDARD.decode(x5c.trim()).map_err(|e| {
            Errors::format(
                BadFormat::Received,
                "Unable to decode certificate (expected base64)",
            ).with_source(e)
        })?;
        Self::try_from_der(&der)
    }

    /// First subject attribute with this `oid` (see [`oid`]), as text.
    pub fn subject_attr(&self, oid: &str) -> Option<String> {
        let (_, cert) = X509Certificate::from_der(&self.der).ok()?;
        let attr = cert
            .subject
            .iter_attributes()
            .find(|attr| attr.attr_type().to_id_string() == oid)?;
        let value = attr.attr_value();
        Some(match value.as_str() {
            Ok(s) => s.to_string(),
            Err(_) => String::from_utf8_lossy(value.data).to_string(),
        })
    }

    /// Subject as RFC 4514 text, e.g. `CN=…, O=…, C=ES`.
    pub fn subject(&self) -> String {
        X509Certificate::from_der(&self.der)
            .map(|(_, c)| c.subject().to_string())
            .unwrap_or_default()
    }

    pub fn issuer(&self) -> String {
        X509Certificate::from_der(&self.der)
            .map(|(_, c)| c.issuer().to_string())
            .unwrap_or_default()
    }

    /// Validity as Unix timestamps: `(not_before, not_after)`.
    pub fn validity(&self) -> (i64, i64) {
        X509Certificate::from_der(&self.der)
            .map(|(_, c)| {
                (
                    c.validity().not_before.timestamp(),
                    c.validity().not_after.timestamp(),
                )
            })
            .unwrap_or((0, 0))
    }

    /// Whether subject and issuer are the same (no CA behind it). Compares names, not signatures.
    pub fn is_self_signed(&self) -> bool {
        self.subject() == self.issuer()
    }

    /// Every certificate of a PEM bundle, in its order (the leaf first, in a chain).
    pub fn chain_from_pem(pem: &str) -> Outcome<Vec<Self>> {
        let mut chain = Vec::new();
        for block in Pem::iter_from_buffer(pem.trim().as_bytes()) {
            let block = block.map_err(|e| Errors::parse("Failed to parse PEM bundle").with_source(e))?;
            if block.label == "CERTIFICATE" {
                chain.push(Self::try_from_der(&block.contents)?);
            }
        }
        if chain.is_empty() {
            // A bare base64 body, as `try_from_pem` takes it.
            chain.push(Self::try_from_pem(pem)?);
        }
        Ok(chain)
    }

    /// Whether `issuer` is the one this certificate names as its issuer (raw DER names).
    pub fn names_as_issuer(&self, issuer: &Certificate) -> bool {
        let (Ok((_, cert)), Ok((_, up))) =
            (X509Certificate::from_der(&self.der), X509Certificate::from_der(&issuer.der))
        else {
            return false;
        };
        cert.issuer().as_raw() == up.subject().as_raw()
    }

    /// Checks that `issuer`'s key signed this certificate.
    pub fn verify_signed_by(&self, issuer: &Certificate) -> Outcome<()> {
        let (_, cert) = X509Certificate::from_der(&self.der)
            .map_err(|e| Errors::parse("Failed to re-parse certificate").with_source(e))?;
        let (_, up) = X509Certificate::from_der(&issuer.der)
            .map_err(|e| Errors::parse("Failed to re-parse issuer certificate").with_source(e))?;
        cert.verify_signature(Some(up.public_key()))
            .map_err(|e| Errors::security("Certificate not signed by its issuer").with_source(e))
    }

    /// Its QCStatements and policies; what does not parse is left out.
    pub fn profile(&self) -> CertProfile {
        let mut profile = CertProfile::default();
        let Ok((_, cert)) = X509Certificate::from_der(&self.der) else {
            return profile;
        };
        for ext in cert.iter_extensions() {
            if let ParsedExtension::CertificatePolicies(policies) = ext.parsed_extension() {
                profile.policies = policies.iter().map(|p| p.policy_id.to_id_string()).collect();
            }
            if ext.oid.to_id_string() == oid::QC_STATEMENTS {
                read_qc_statements(ext.value, &mut profile);
            }
        }
        profile
    }

    /// Whether it is a certification authority (`basicConstraints`).
    pub fn is_ca(&self) -> bool {
        X509Certificate::from_der(&self.der)
            .map(|(_, c)| c.is_ca())
            .unwrap_or(false)
    }

    /// Whether its key may sign certificates (`keyUsage`; without it, unrestricted).
    pub fn can_sign_certs(&self) -> bool {
        let Ok((_, cert)) = X509Certificate::from_der(&self.der) else {
            return false;
        };
        match cert.key_usage() {
            Ok(Some(usage)) => usage.value.key_cert_sign(),
            Ok(None) => true,
            Err(_) => false,
        }
    }

    pub fn der(&self) -> &[u8] {
        &self.der
    }

    /// The certificate as an `x5c` entry: standard base64 of the DER (RFC 7517 §4.7).
    pub fn x5c(&self) -> String {
        STANDARD.encode(&self.der)
    }

    pub fn thumbprint_sha256(&self) -> String {
        let hash = Sha256::digest(&self.der);
        URL_SAFE_NO_PAD.encode(hash)
    }

    pub fn check_validity(&self) -> Outcome<()> {
        let (_, cert) = X509Certificate::from_der(&self.der)
            .map_err(|e| Errors::security("Failed to re-parse certificate").with_source(e))?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| Errors::security("System clock is before UNIX epoch").with_source(e))?
            .as_secs() as i64;

        let not_before = cert.validity().not_before.timestamp();
        let not_after = cert.validity().not_after.timestamp();

        if now < not_before {
            return Err(Errors::security("Certificate is not yet valid"));
        }
        if now > not_after {
            return Err(Errors::security("Certificate has expired"));
        }
        Ok(())
    }

    pub fn public_key(&self) -> Outcome<PublicKey> {
        let (_, cert) = X509Certificate::from_der(&self.der)
            .map_err(|e| Errors::parse("Failed to re-parse certificate").with_source(e))?;

        PublicKey::try_from_pkcs8_der(cert.public_key().raw)
    }
}

/// QCStatements ::= SEQUENCE OF SEQUENCE { statementId OID, statementInfo ANY OPTIONAL }.
fn read_qc_statements(der: &[u8], profile: &mut CertProfile) {
    let Ok((_, statements)) = x509_parser::der_parser::parse_der(der) else {
        return;
    };
    let Ok(statements) = statements.as_sequence() else {
        return;
    };
    for statement in statements {
        let Ok(parts) = statement.as_sequence() else { continue };
        let Some(id) = parts.first().and_then(|p| p.as_oid().ok()).map(|o| o.to_id_string()) else {
            continue;
        };
        match id.as_str() {
            oid::QC_COMPLIANCE => profile.qualified = true,
            oid::QC_SSCD => profile.qscd = true,
            oid::QC_TYPE => {
                let types = parts.get(1).and_then(|p| p.as_sequence().ok()).into_iter().flatten();
                for t in types.filter_map(|t| t.as_oid().ok().map(|o| o.to_id_string())) {
                    let name = match t.as_str() {
                        oid::QC_TYPE_ESIGN => "esign",
                        oid::QC_TYPE_ESEAL => "eseal",
                        oid::QC_TYPE_WEB => "web",
                        _ => continue,
                    };
                    profile.qc_types.push(name.to_string());
                }
            }
            _ => {}
        }
    }
}

fn normalize_pem(cert: &str) -> String {
    let cert = cert.trim();
    if cert.starts_with("-----BEGIN CERTIFICATE-----") {
        return cert.to_string();
    }
    format!(
        "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----",
        cert
    )
}
