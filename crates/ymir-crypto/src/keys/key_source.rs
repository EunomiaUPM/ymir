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
use super::{Alg, PublicKey};
use crate::certs::Certificate;
use ymir_core::errors::Outcome;
#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The key that signs an HTTP request: a certificate or a bare public key.
pub enum KeySource {
    Cert(Certificate),
    PublicKey(PublicKey),
}

impl KeySource {
    pub fn thumbprint(&self) -> Outcome<String> {
        match self {
            KeySource::Cert(cert) => Ok(cert.thumbprint_sha256()),
            KeySource::PublicKey(key) => key.jwk_thumbprint(),
        }
    }
    pub fn check_validity(&self) -> Outcome<()> {
        if let KeySource::Cert(cert) = self {
            cert.check_validity()?;
        }
        Ok(())
    }
    pub fn verify_bytes(&self, data: &[u8], sig: &[u8], alg: &Alg) -> Outcome<()> {
        match self {
            KeySource::Cert(cert) => cert.public_key()?.verify_bytes(data, sig, alg),
            KeySource::PublicKey(key) => key.verify_bytes(data, sig, alg),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
/// [`KeySource`] as stored: the certificate PEM or the JWK.
pub enum DbKeySource {
    Cert(String),
    PublicKey(Value),
}
