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

use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::certs::CertProfile;

use crate::errors::TrustErrors;
use crate::revocation::RevocationStatus;

/// What a trusted chain came to.
#[derive(Clone, Debug)]
pub struct CertDecision {
    /// Subject of the anchor reached.
    pub anchor: String,
    pub provider: Option<String>,
    /// Subjects from the leaf up to the anchor.
    pub path: Vec<String>,
    /// Subject of the leaf.
    pub subject: String,
    /// ETSI EN 319 412-1 identifier of the leaf, e.g. `VATES-B12345678`.
    pub organization_identifier: Option<String>,
    pub country: Option<String>,
    /// When the leaf expires, as a Unix timestamp.
    pub not_after: i64,
    /// What the leaf declares: qualified, type (seal, signature) and policies.
    pub profile: CertProfile,
    /// Revocation of the links below the anchor, the worst one (revoked, not known, good);
    /// `None`, not checked.
    pub revocation: Option<RevocationStatus>,
}

impl CertDecision {
    /// An EU qualified certificate of an organisation: a seal, or a representative's (both carry
    /// its `organizationIdentifier`).
    pub fn require_qualified_organisation(&self) -> Outcome<()> {
        if !self.profile.qualified {
            return Err(Errors::not_qualified(format!(
                "{} is not an EU qualified certificate",
                self.subject
            )));
        }
        if self.organization_identifier.is_none() {
            let whose = if self.profile.for_natural_person() {
                "a natural person"
            } else {
                "no organisation"
            };
            return Err(Errors::not_qualified(format!(
                "{} is issued to {whose}: it has no organizationIdentifier",
                self.subject
            )));
        }
        Ok(())
    }

    /// Refuses a revoked link, whatever the mode.
    pub fn require_not_revoked(&self) -> Outcome<()> {
        match &self.revocation {
            Some(RevocationStatus::Revoked { source, .. }) => {
                Err(Errors::cert_revoked(&self.subject, source))
            }
            _ => Ok(()),
        }
    }

    /// Refuses when the revocation of a link could not be checked.
    pub fn require_known_revocation(&self) -> Outcome<()> {
        match &self.revocation {
            Some(RevocationStatus::Unknown { why }) => {
                Err(Errors::revocation_unknown(&self.subject, why))
            }
            _ => Ok(()),
        }
    }
}
