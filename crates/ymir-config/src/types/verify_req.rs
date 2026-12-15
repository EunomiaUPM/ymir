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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

use serde::{Deserialize, Serialize};

use crate::traits::VerifyReqConfigTrait;
use ymir_core::errors::{EditableErrors, Errors, Outcome};
use ymir_core::types::EditableTrait;
use ymir_vc::types::VcRequirement;
use ymir_oid4vc::verification::RequestPassing;

/// Verification compliance matrix specifying required credential parameters and trust anchors.
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default)]
pub struct VerifyReqConfig {
    /// Whether GNAP clients may come with a certificate; same YAML keys as before.
    #[serde(flatten)]
    pub cert: CertConfig,
    /// The credentials asked for, every entry: a type, `[A, B]` (any one), or `one_of` options
    /// (an option of several types needs all of them).
    pub vcs_requested: Vec<VcRequirement>,
    pub request_passing: RequestPassing,
}

/// GNAP clients that present a certificate instead of credentials.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct CertConfig {
    /// Whether a certificate is accepted at all.
    pub is_cert_allowed: bool,
    /// Whether such a grant is approved without an operator.
    pub auto_approve_cert: bool,
    /// How far the certificate is trusted: light (dates) or strict (chain to a trust anchor).
    pub mode: TrustMode,
    /// In strict mode, a certificate whose revocation cannot be checked (no OCSP answer, no CRL).
    pub revocation_unknown: RevocationUnknown,
}

impl EditableTrait for CertConfig {
    fn validate(&self) -> Outcome<()> {
        if self.auto_approve_cert && !self.is_cert_allowed {
            return Err(Errors::invalid_section("auto_approve_cert needs is_cert_allowed"));
        }
        Ok(())
    }
}

/// What strict mode does when the revocation of a certificate cannot be checked.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RevocationUnknown {
    #[default]
    Refuse,
    Accept,
}

/// Light: dates only, the chain is checked and only logged. Strict: it has to reach a trust anchor.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TrustMode {
    #[default]
    Light,
    Strict,
}

impl VerifyReqConfigTrait for VerifyReqConfig {
    fn verify_req_config(&self) -> &VerifyReqConfig {
        self
    }
}
