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

use crate::config::{DidConfig, DidConfigTrait, WalletConfig, WalletConfigTrait};

/// Where the fafnir wallet is and which DID the agent registers in it.
pub struct FafnirConfig {
    wallet: WalletConfig,
    did: DidConfig,
}

impl FafnirConfig {
    pub fn new(wallet: WalletConfig, did: DidConfig) -> Self {
        Self { wallet, did }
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
