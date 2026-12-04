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

//! [`CertTrust`] against the anchors of an [`AnchorSource`]: names, signatures, dates and CA flags.
//! Revocation (OCSP, CRL) is not checked yet: phase 3 of the trust plan.

use std::sync::Arc;

use tracing::info;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::keys::{Certificate, oid};

use super::{CertDecision, CertTrust};
use crate::anchors::{AnchorSource, TrustAnchor};

/// Longest chain followed, anchor excluded.
const MAX_DEPTH: usize = 5;

pub struct ChainValidator {
    anchors: Arc<dyn AnchorSource>,
}

impl ChainValidator {
    pub fn new(anchors: Arc<dyn AnchorSource>) -> Self {
        Self { anchors }
    }
}

#[async_trait::async_trait]
impl CertTrust for ChainValidator {
    async fn check(&self, chain: &[Certificate]) -> Outcome<CertDecision> {
        let leaf = chain
            .first()
            .ok_or_else(|| Errors::security("No certificate to check", None))?;
        let anchors = self.anchors.anchors();
        // A participant is never an authority: a self-signed certificate set as anchor does not pass.
        if anchors.iter().any(|a| a.cert.der() == leaf.der()) {
            return Err(Errors::security(
                format!("{} is a trust anchor itself, not a certificate one issued", leaf.subject()),
                None,
            ));
        }

        let mut path = vec![leaf.subject()];
        let mut current = leaf.clone();
        for _ in 0..MAX_DEPTH {
            current.check_validity()?;
            if let Some(anchor) = signed_by(&current, anchors.iter().map(|a| (&a.cert, a)))? {
                anchor.cert.check_validity()?;
                path.push(anchor.cert.subject());
                info!(subject = %leaf.subject(), anchor = %anchor.cert.subject(), "Certificate chain trusted");
                return Ok(decision(leaf, anchor, path));
            }
            let up = signed_by(&current, chain[1..].iter().map(|c| (c, c)))?.ok_or_else(|| {
                Errors::security(format!("{} does not reach a trust anchor", current.subject()), None)
            })?;
            if up.der() == current.der() {
                return Err(Errors::security(
                    format!("{} is self-signed and not a trust anchor", current.subject()),
                    None,
                ));
            }
            if !up.is_ca() || !up.can_sign_certs() {
                return Err(Errors::security(
                    format!("{} is not a certification authority", up.subject()),
                    None,
                ));
            }
            path.push(up.subject());
            current = up.clone();
        }
        Err(Errors::security("Certificate chain too long", None))
    }
}

/// The candidate whose certificate issued `cert`: named as its issuer and whose key signed it.
fn signed_by<'a, T>(
    cert: &Certificate,
    candidates: impl Iterator<Item = (&'a Certificate, &'a T)>,
) -> Outcome<Option<&'a T>> {
    let mut named = None;
    for (candidate, item) in candidates {
        if !cert.names_as_issuer(candidate) {
            continue;
        }
        match cert.verify_signed_by(candidate) {
            Ok(()) => return Ok(Some(item)),
            Err(e) => named = Some(e),
        }
    }
    // Named but no signature verified: a forged or broken chain, not just an unknown issuer.
    match named {
        Some(e) => Err(e),
        None => Ok(None),
    }
}

fn decision(leaf: &Certificate, anchor: &TrustAnchor, path: Vec<String>) -> CertDecision {
    CertDecision {
        anchor: anchor.cert.subject(),
        provider: anchor.provider.clone(),
        path,
        subject: leaf.subject(),
        organization_identifier: leaf.subject_attr(oid::ORGANIZATION_IDENTIFIER),
        country: leaf.subject_attr(oid::COUNTRY),
        not_after: leaf.validity().1,
        profile: leaf.profile(),
    }
}
