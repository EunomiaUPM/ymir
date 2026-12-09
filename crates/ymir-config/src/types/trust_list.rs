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
pub struct TrustListConfig {
    #[serde(default = "enabled")]
    pub enabled: bool,
    #[serde(default = "lotl_url")]
    pub lotl_url: String,
    /// Countries as the LOTL names them (`ES`; Greece is `EL`).
    #[serde(default = "countries")]
    pub countries: Vec<String>,
    /// Providers, by part of the name the lists give them (`FNMT-RCM`); empty, all of them.
    #[serde(default)]
    pub providers: Vec<String>,
    /// Service types, the end of their ETSI URI (`CA/QC`: CA of qualified certificates).
    #[serde(default = "service_types")]
    pub service_types: Vec<String>,
}

impl Default for TrustListConfig {
    fn default() -> Self {
        Self {
            enabled: enabled(),
            lotl_url: lotl_url(),
            countries: countries(),
            providers: Vec::new(),
            service_types: service_types(),
        }
    }
}

fn enabled() -> bool {
    true
}

fn lotl_url() -> String {
    EU_LOTL_URL.to_string()
}

fn countries() -> Vec<String> {
    vec!["ES".to_string()]
}

fn service_types() -> Vec<String> {
    vec!["CA/QC".to_string()]
}
