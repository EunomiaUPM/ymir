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

use serde_json::Value;
use tracing::warn;
use ymir_crypto::certs::Certificate;

use super::AnchorEntry;

/// An authority trusted as the root of a chain.
#[derive(Clone)]
pub struct TrustAnchor {
    pub cert: Certificate,
    /// Trust service provider, e.g. `FNMT-RCM`.
    pub provider: Option<String>,
    /// ISO 3166 country of the provider.
    pub country: Option<String>,
}

impl TrustAnchor {
    /// The anchors of a stored list of [`AnchorEntry`]; what does not parse is left out (logged).
    pub fn from_value(value: &Value) -> Vec<TrustAnchor> {
        match serde_json::from_value::<Vec<AnchorEntry>>(value.clone()) {
            Ok(entries) => Self::from_entries(entries),
            Err(e) => {
                warn!(error = %e, "Trust anchors: not a list of {{pem, provider, country}}");
                Vec::new()
            }
        }
    }

    /// The anchors of these entries (each PEM may hold several); what does not parse is left out.
    pub fn from_entries(entries: Vec<AnchorEntry>) -> Vec<TrustAnchor> {
        let mut anchors = Vec::new();
        for entry in entries {
            match Certificate::chain_from_pem(&entry.pem) {
                Ok(certs) => anchors.extend(certs.into_iter().map(|cert| TrustAnchor {
                    cert,
                    provider: entry.provider.clone(),
                    country: entry.country.clone(),
                })),
                Err(e) => warn!(error = %e, provider = ?entry.provider, "Trust anchor left out"),
            }
        }
        anchors
    }
}
