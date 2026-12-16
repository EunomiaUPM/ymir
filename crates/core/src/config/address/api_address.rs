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

use super::{AddressConfigTrait, HostSetConfig};

/// Where an API is served: its hosts and its version. The `address` block of an agent's config,
/// and the address of each peer it calls.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ApiAddress {
    #[serde(flatten)]
    pub hosts: HostSetConfig,
    /// The routes hang from `/api/<version>`.
    pub version: String,
}

impl Default for ApiAddress {
    fn default() -> Self {
        Self::new(HostSetConfig::default(), "v1")
    }
}

impl ApiAddress {
    pub fn new(hosts: HostSetConfig, version: impl Into<String>) -> Self {
        Self {
            hosts,
            version: version.into(),
        }
    }
}

impl AddressConfigTrait for ApiAddress {
    fn address(&self) -> &ApiAddress {
        self
    }
}
