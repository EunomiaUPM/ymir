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

use x509_parser::prelude::*;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::certs::Certificate;

use super::answer::Answer;
use super::{DEFAULT_TTL, RevocationStatus, SKEW, bad, now};

/// The status of `cert` in the CRL `der`, once checked: signed by `issuer` and current.
pub(super) fn read(der: &[u8], cert: &Certificate, issuer: &Certificate) -> Outcome<Answer> {
    let (_, crl) =
        CertificateRevocationList::from_der(der).map_err(|e| bad("CRL not readable", e))?;
    let (_, up) =
        X509Certificate::from_der(issuer.der()).map_err(|e| bad("Issuer not readable", e))?;
    crl.verify_signature(up.public_key())
        .map_err(|e| bad("CRL not signed by the issuer", e))?;
    if crl.last_update().timestamp() > now() + SKEW {
        return Err(Errors::security("CRL issued in the future"));
    }
    if crl
        .next_update()
        .is_some_and(|t| t.timestamp() < now() - SKEW)
    {
        return Err(Errors::security(
            "CRL out of date: its nextUpdate has passed",
        ));
    }
    let until = crl
        .next_update()
        .map(|t| t.timestamp())
        .unwrap_or(now() + DEFAULT_TTL);
    let (_, leaf) =
        X509Certificate::from_der(cert.der()).map_err(|e| bad("Certificate not readable", e))?;
    let revoked = crl
        .iter_revoked_certificates()
        .find(|r| r.raw_serial() == leaf.raw_serial());
    let status = match revoked {
        Some(r) => RevocationStatus::Revoked {
            source: "crl",
            at: Some(r.revocation_date.timestamp()),
        },
        None => RevocationStatus::Good {
            source: "crl",
            until: Some(until),
        },
    };
    Ok(Answer { status, until })
}
