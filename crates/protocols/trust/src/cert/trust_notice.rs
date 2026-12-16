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

use serde::{Deserialize, Serialize};
use ymir_crypto::certs::Certificate;

use super::CertTrustTrait;

/// Whether a certificate's chain reaches a trust anchor: which one, or why not. Tells, never refuses.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrustNotice {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trusted_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untrusted: Option<String>,
}

impl TrustNotice {
    /// Checks `chain` (the leaf first) with `trust`; a revoked link counts as not trusted.
    pub async fn check(trust: &dyn CertTrustTrait, chain: &[Certificate]) -> Self {
        let anchor = match trust.check(chain).await {
            Ok(decision) => decision.require_not_revoked().map(|()| decision.anchor),
            Err(e) => Err(e),
        };
        match anchor {
            Ok(anchor) => Self {
                trusted_by: Some(anchor),
                untrusted: None,
            },
            Err(e) => Self {
                trusted_by: None,
                untrusted: Some(e.reason().to_string()),
            },
        }
    }
}
