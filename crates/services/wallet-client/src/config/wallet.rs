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

use ymir_core::config::address::{ApiAddress, HostConfig, HostSetConfig};

use super::WalletConfigTrait;

/// Which wallet the app talks to.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub enum WalletInstance {
    #[default]
    Fafnir,
}

/// Technical exposure matrix defining wallet instance characteristics and gateway endpoints.
#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct WalletConfig {
    /// Active runtime state profile tracker.
    pub wallet: WalletInstance,
    /// Where the wallet's API is served (`/api/<version>`); its `grpc` host, when the agent talks
    /// to the wallet over gRPC.
    pub api: ApiAddress,
}

impl Default for WalletConfig {
    fn default() -> Self {
        Self {
            wallet: WalletInstance::Fafnir,
            api: ApiAddress::new(
                HostSetConfig {
                    http: HostConfig::local("7001"),
                    grpc: None,
                },
                "v1",
            ),
        }
    }
}

impl WalletConfigTrait for WalletConfig {
    fn wallet_config(&self) -> &WalletConfig {
        self
    }
}
