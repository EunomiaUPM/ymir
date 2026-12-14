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

use ymir_config::traits::{DidConfigTrait, HostsConfigTrait, WalletConfigTrait};
use ymir_config::types::{CommonHostsConfig, DidConfig, HostType, WalletConfig};

/// Where the fafnir wallet is and which DID the agent registers in it.
pub struct FafnirConfig {
    hosts: CommonHostsConfig,
    wallet: WalletConfig,
    did: DidConfig,
}

impl FafnirConfig {
    pub fn new(hosts: CommonHostsConfig, wallet: WalletConfig, did: DidConfig) -> Self {
        Self { hosts, wallet, did }
    }

    /// The wallet's API.
    pub(crate) fn api_url(&self) -> String {
        self.get_wallet_api_url(HostType::Http)
    }

    /// The URL of `segments` in the wallet's API, each one percent-encoded (an id may hold `/`).
    pub(crate) fn endpoint(&self, segments: &[&str]) -> String {
        let path: Vec<String> = segments.iter().map(|s| urlencoding::encode(s).into_owned()).collect();
        format!("{}/{}", self.api_url(), path.join("/"))
    }
}

impl HostsConfigTrait for FafnirConfig {
    fn hosts(&self) -> &CommonHostsConfig {
        &self.hosts
    }
}

impl WalletConfigTrait for FafnirConfig {
    fn wallet_config(&self) -> &WalletConfig {
        &self.wallet
    }
}

impl DidConfigTrait for FafnirConfig {
    fn did_config(&self) -> &DidConfig {
        &self.did
    }
}
