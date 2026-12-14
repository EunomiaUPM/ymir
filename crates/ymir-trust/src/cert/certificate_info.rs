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

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ymir_crypto::certs::{Certificate, oid};

/// What a certificate says of itself, as an API shows it.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CertificateInfo {
    pub subject: String,
    pub issuer: String,
    pub not_before: Option<DateTime<Utc>>,
    pub not_after: Option<DateTime<Utc>>,
    /// SHA-256 of the DER, base64url.
    pub fingerprint: String,
    /// ETSI EN 319 412-1 legal person identifier (`VATES-…`), when it has one.
    pub organization_identifier: Option<String>,
    pub self_signed: bool,
}

impl CertificateInfo {
    pub fn describe(cert: &Certificate) -> Self {
        Self {
            subject: cert.subject(),
            issuer: cert.issuer(),
            not_before: DateTime::from_timestamp(cert.not_before(), 0),
            not_after: DateTime::from_timestamp(cert.not_after(), 0),
            fingerprint: cert.thumbprint_sha256(),
            organization_identifier: cert.subject_attr(oid::ORGANIZATION_IDENTIFIER),
            self_signed: cert.is_self_signed(),
        }
    }
}
