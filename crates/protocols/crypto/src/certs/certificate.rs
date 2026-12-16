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
use chrono::Utc;
use sha2::{Digest, Sha256};
use x509_parser::pem::{Pem, parse_x509_pem};
use x509_parser::prelude::*;

use super::profile::read_qc_statements;
use super::{CertProfile, oid};
use crate::keys::{PrivateKey, PublicKey};
use ymir_core::errors::{BadFormat, Errors, Outcome};

/// An X.509 certificate, kept as DER.
#[derive(Clone)]
pub struct Certificate {
    der: Vec<u8>,
}

impl Certificate {
    pub fn try_from_der(der: &[u8]) -> Outcome<Self> {
        X509Certificate::from_der(der).map_err(|e| {
            Errors::format(BadFormat::Received, "Invalid certificate structure").with_source(e)
        })?;
        Ok(Self { der: der.to_vec() })
    }

    pub fn try_from_pem(cert_pem: &str) -> Outcome<Self> {
        let normalized = normalize_pem(cert_pem);
        let (_, pem) = parse_x509_pem(normalized.as_bytes()).map_err(|e| {
            Errors::format(BadFormat::Received, "Invalid certificate PEM").with_source(e)
        })?;
        Self::try_from_der(&pem.contents)
    }

    /// From an `x5c` entry: standard base64 of the DER.
    pub fn try_from_x5c(x5c: &str) -> Outcome<Self> {
        let der = STANDARD.decode(x5c.trim()).map_err(|e| {
            Errors::format(
                BadFormat::Received,
                "Unable to decode certificate (expected base64)",
            )
            .with_source(e)
        })?;
        Self::try_from_der(&der)
    }

    /// Every certificate of a PEM bundle, in its order (the leaf first, in a chain).
    pub fn chain_from_pem(pem: &str) -> Outcome<Vec<Self>> {
        let mut chain = Vec::new();
        for block in Pem::iter_from_buffer(pem.trim().as_bytes()) {
            let block = block.map_err(|e| {
                Errors::format(BadFormat::Received, "Invalid PEM bundle").with_source(e)
            })?;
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

    /// The parsed certificate; its DER was already checked on construction.
    fn x509(&self) -> Outcome<X509Certificate<'_>> {
        X509Certificate::from_der(&self.der)
            .map(|(_, cert)| cert)
            .map_err(|e| Errors::parse("Failed to re-parse certificate").with_source(e))
    }

    /// First subject attribute with this `oid` (see [`oid`]), as text.
    pub fn subject_attr(&self, oid: &str) -> Option<String> {
        let cert = self.x509().ok()?;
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
        self.x509()
            .map(|c| c.subject().to_string())
            .unwrap_or_default()
    }

    pub fn issuer(&self) -> String {
        self.x509()
            .map(|c| c.issuer().to_string())
            .unwrap_or_default()
    }

    /// Start of its validity, Unix time; 0 if unreadable.
    pub fn not_before(&self) -> i64 {
        self.x509()
            .map(|c| c.validity().not_before.timestamp())
            .unwrap_or(0)
    }

    /// End of its validity, Unix time; 0 if unreadable.
    pub fn not_after(&self) -> i64 {
        self.x509()
            .map(|c| c.validity().not_after.timestamp())
            .unwrap_or(0)
    }

    /// Whether subject and issuer are the same (no CA behind it). Compares names, not signatures.
    pub fn is_self_signed(&self) -> bool {
        self.subject() == self.issuer()
    }

    /// Whether `issuer` is the one this certificate names as its issuer (raw DER names).
    pub fn names_as_issuer(&self, issuer: &Certificate) -> bool {
        let (Ok(cert), Ok(up)) = (self.x509(), issuer.x509()) else {
            return false;
        };
        cert.issuer().as_raw() == up.subject().as_raw()
    }

    /// Checks that `issuer`'s key signed this certificate.
    pub fn verify_signed_by(&self, issuer: &Certificate) -> Outcome<()> {
        let (cert, up) = (self.x509()?, issuer.x509()?);
        cert.verify_signature(Some(up.public_key()))
            .map_err(|e| Errors::security("Certificate not signed by its issuer").with_source(e))
    }

    /// Its QCStatements and policies; what does not parse is left out.
    pub fn profile(&self) -> CertProfile {
        let mut profile = CertProfile::default();
        let Ok(cert) = self.x509() else {
            return profile;
        };
        for ext in cert.iter_extensions() {
            if let ParsedExtension::CertificatePolicies(policies) = ext.parsed_extension() {
                profile.policies = policies
                    .iter()
                    .map(|p| p.policy_id.to_id_string())
                    .collect();
            }
            if ext.oid.to_id_string() == oid::QC_STATEMENTS {
                read_qc_statements(ext.value, &mut profile);
            }
        }
        profile
    }

    /// Whether it is a certification authority (`basicConstraints`).
    pub fn is_ca(&self) -> bool {
        self.x509().map(|c| c.is_ca()).unwrap_or(false)
    }

    /// Whether its key may sign certificates (`keyUsage`; without it, unrestricted).
    pub fn can_sign_certs(&self) -> bool {
        let Ok(cert) = self.x509() else {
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
        let cert = self.x509()?;
        let now = Utc::now().timestamp();

        if now < cert.validity().not_before.timestamp() {
            return Err(Errors::security("Certificate is not yet valid"));
        }
        if now > cert.validity().not_after.timestamp() {
            return Err(Errors::security("Certificate has expired"));
        }
        Ok(())
    }

    pub fn public_key(&self) -> Outcome<PublicKey> {
        PublicKey::try_from_pkcs8_der(self.x509()?.public_key().raw)
    }

    /// Refuses `key` unless this certificate holds its public half.
    pub fn check_key(&self, key: &PrivateKey) -> Outcome<()> {
        if key.public_key().jwk_thumbprint()? != self.public_key()?.jwk_thumbprint()? {
            return Err(Errors::format(
                BadFormat::Received,
                "The certificate is not of this private key",
            ));
        }
        Ok(())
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
