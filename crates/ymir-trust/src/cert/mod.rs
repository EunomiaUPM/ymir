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

//! Whether a certificate chain reaches a trust anchor.

mod chain;

pub use chain::ChainValidator;

use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::keys::{CertProfile, Certificate};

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
            return Err(Errors::security(format!("{} is not an EU qualified certificate", self.subject), None));
        }
        if self.organization_identifier.is_none() {
            let whose = if self.profile.for_natural_person() { "a natural person" } else { "no organisation" };
            return Err(Errors::security(
                format!("{} is issued to {whose}: it has no organizationIdentifier", self.subject),
                None,
            ));
        }
        Ok(())
    }
}

impl CertDecision {
    /// Refuses a revoked link, whatever the mode.
    pub fn require_not_revoked(&self) -> Outcome<()> {
        match &self.revocation {
            Some(RevocationStatus::Revoked { source, .. }) => {
                Err(Errors::security(format!("{} is revoked ({source})", self.subject), None))
            }
            _ => Ok(()),
        }
    }

    /// Refuses when the revocation of a link could not be checked.
    pub fn require_known_revocation(&self) -> Outcome<()> {
        match &self.revocation {
            Some(RevocationStatus::Unknown { why }) => Err(Errors::security(
                format!("{}: revocation could not be checked ({why})", self.subject),
                None,
            )),
            _ => Ok(()),
        }
    }
}

#[async_trait::async_trait]
pub trait CertTrust: Send + Sync {
    /// Checks `chain`: the leaf first, then any intermediates the holder sent.
    async fn check(&self, chain: &[Certificate]) -> Outcome<CertDecision>;
}
