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

//! Which services of the EU trusted lists count as trust anchors.

use serde::{Deserialize, Serialize};

/// The EU List of Trusted Lists (LOTL).
pub const EU_LOTL_URL: &str = "https://ec.europa.eu/tools/lotl/eu-lotl.xml";

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TrustListConfig {
    pub enabled: bool,
    pub lotl_url: String,
    /// Countries as the LOTL names them (`ES`; Greece is `EL`).
    pub countries: Vec<String>,
    /// Providers, by part of the name the lists give them (`FNMT-RCM`); empty, all of them.
    pub providers: Vec<String>,
    /// Service types, the end of their ETSI URI (`CA/QC`: CA of qualified certificates).
    pub service_types: Vec<String>,
}

impl Default for TrustListConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            lotl_url: EU_LOTL_URL.to_string(),
            countries: vec!["ES".to_string()],
            providers: Vec::new(),
            service_types: vec!["CA/QC".to_string()],
        }
    }
}
