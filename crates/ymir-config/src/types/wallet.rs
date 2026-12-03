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

use crate::traits::WalletConfigTrait;
use crate::types::CommonHostsConfig;

/// Which wallet the app talks to.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub enum WalletInstance {
    #[default]
    Fafnir,
    WaltId,
}

/// Technical exposure matrix defining wallet instance characteristics and gateway endpoints.
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct WalletConfig {
    /// Active runtime state profile tracker. Leverages internal `Default` implementations.
    #[serde(default)]
    pub wallet: WalletInstance,
    /// Multi-transport routing descriptors dedicated to wallet network integrations.
    pub api: CommonHostsConfig,
}

impl WalletConfigTrait for WalletConfig {
    fn wallet_config(&self) -> &WalletConfig {
        self
    }
}
