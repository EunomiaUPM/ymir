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

//! [`CertTrustTrait`] against the anchors in use (a `Live` list): names, signatures, dates
//! and CA flags, and, with a [`RevocationChecker`], the revocation of each link below the anchor
//! (said in the decision: the caller refuses a revoked one, see
//! [`CertDecision::require_not_revoked`]).

use std::sync::Arc;

use tracing::info;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::Live;
use ymir_crypto::certs::{Certificate, oid};

use super::{CertDecision, CertTrustTrait};
use crate::anchors::TrustAnchor;
use crate::errors::TrustErrors;
use crate::revocation::{RevocationChecker, RevocationStatus};

/// Longest chain followed, anchor excluded.
const MAX_DEPTH: usize = 5;

pub struct ChainValidator {
    anchors: Live<Vec<TrustAnchor>>,
    revocation: Option<Arc<RevocationChecker>>,
}

impl ChainValidator {
    /// Reads `anchors` on every check, so a new list is used as soon as it is set.
    pub fn new(anchors: Live<Vec<TrustAnchor>>) -> Self {
        Self {
            anchors,
            revocation: None,
        }
    }

    /// Also asks whether each link below the anchor is revoked.
    pub fn with_revocation(mut self, checker: Arc<RevocationChecker>) -> Self {
        self.revocation = Some(checker);
        self
    }

    /// The worst status of the links: revoked, then not known, then good.
    async fn revocation(&self, links: &[Certificate]) -> Option<RevocationStatus> {
        let checker = self.revocation.as_ref()?;
        let rank = |s: &RevocationStatus| match s {
            RevocationStatus::Revoked { .. } => 2,
            RevocationStatus::Unknown { .. } => 1,
            RevocationStatus::Good { .. } => 0,
        };
        let mut worst: Option<RevocationStatus> = None;
        for pair in links.windows(2) {
            let status = checker.status(&pair[0], &pair[1]).await;
            if let RevocationStatus::Revoked { source, .. } = &status {
                tracing::warn!(subject = %pair[0].subject(), source, "Certificate revoked");
            }
            if worst.as_ref().is_none_or(|w| rank(&status) > rank(w)) {
                worst = Some(status);
            }
        }
        worst
    }
}

#[async_trait::async_trait]
impl CertTrustTrait for ChainValidator {
    async fn check(&self, chain: &[Certificate]) -> Outcome<CertDecision> {
        let leaf = chain
            .first()
            .ok_or_else(|| Errors::format(BadFormat::Received, "No certificate to check"))?;
        let anchors = self.anchors.get();
        // A participant is never an authority: a self-signed certificate set as anchor does not pass.
        if anchors.iter().any(|a| a.cert.der() == leaf.der()) {
            return Err(Errors::untrusted(format!(
                "{} is a trust anchor itself, not a certificate one issued",
                leaf.subject()
            )));
        }

        let mut path = vec![leaf.subject()];
        let mut links = vec![leaf.clone()];
        let mut current = leaf.clone();
        for _ in 0..MAX_DEPTH {
            current.check_validity().map_err(untrusted)?;
            if let Some(anchor) = signed_by(&current, anchors.iter().map(|a| (&a.cert, a)))? {
                anchor.cert.check_validity().map_err(untrusted)?;
                path.push(anchor.cert.subject());
                links.push(anchor.cert.clone());
                let revocation = self.revocation(&links).await;
                info!(subject = %leaf.subject(), anchor = %anchor.cert.subject(), revocation = ?revocation, "Certificate chain trusted");
                let mut decision = decision(leaf, anchor, path);
                decision.revocation = revocation;
                return Ok(decision);
            }
            let up = signed_by(&current, chain[1..].iter().map(|c| (c, c)))?.ok_or_else(|| {
                Errors::untrusted(format!(
                    "{} does not reach a trust anchor",
                    current.subject()
                ))
            })?;
            if up.der() == current.der() {
                return Err(Errors::untrusted(format!(
                    "{} is self-signed and not a trust anchor",
                    current.subject()
                )));
            }
            if !up.is_ca() || !up.can_sign_certs() {
                return Err(Errors::untrusted(format!(
                    "{} is not a certification authority",
                    up.subject()
                )));
            }
            path.push(up.subject());
            links.push(up.clone());
            current = up.clone();
        }
        Err(Errors::untrusted(format!(
            "{}: certificate chain too long",
            leaf.subject()
        )))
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
        Some(e) => Err(untrusted(e)),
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
        not_after: leaf.not_after(),
        profile: leaf.profile(),
        revocation: None,
    }
}

/// A failure on the way up (a date, a signature) as [`TrustError::Untrusted`](crate::TrustError).
fn untrusted(e: Errors) -> Errors {
    Errors::untrusted(e.reason().to_string()).with_source(e)
}
