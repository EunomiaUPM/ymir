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
use ymir_config::types::DidConfig;
use ymir_config::types::{CommonHostsConfig, WalletConfig};

/// Retired legacy configuration placeholder; use `FafnirConfig` instead.
#[deprecated(note = "WaltId wallet adapter has been retired; use Fafnir instead")]
pub struct WaltIdConfig {
    hosts: CommonHostsConfig,
    ssi_wallet_config: WalletConfig,

    did_config: DidConfig,
}

#[allow(deprecated)]
impl WaltIdConfig {
    pub fn new(
        hosts: CommonHostsConfig,
        ssi_wallet_config: WalletConfig,
        did_config: DidConfig,
    ) -> Self {
        Self {
            hosts,
            ssi_wallet_config,
            did_config,
        }
    }
}

#[allow(deprecated)]
impl HostsConfigTrait for WaltIdConfig {
    fn hosts(&self) -> &CommonHostsConfig {
        &self.hosts
    }
}

#[allow(deprecated)]
impl WalletConfigTrait for WaltIdConfig {
    fn wallet_config(&self) -> &WalletConfig {
        &self.ssi_wallet_config
    }
}

#[allow(deprecated)]
impl DidConfigTrait for WaltIdConfig {
    fn did_config(&self) -> &DidConfig {
        &self.did_config
    }
}
