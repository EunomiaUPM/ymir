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


use super::{ApiAddress, HostSetConfig, HostSetConfigTrait, Transport};

/// Configs that carry the `address` block.
pub trait AddressConfigTrait {
    fn address(&self) -> &ApiAddress;

    /// Its hosts, one per transport ([`HostSetConfigTrait`] builds their URLs and ports).
    fn hosts(&self) -> &HostSetConfig {
        &self.address().hosts
    }

    /// `/api/<version>`.
    fn api_path(&self) -> String {
        format!("/api/{}", self.address().version)
    }

    /// `<host><api path>`, e.g. `https://x.org/api/v1`.
    fn base_url(&self, transport: Transport) -> String {
        format!("{}{}", self.hosts().url(transport), self.api_path())
    }
}
