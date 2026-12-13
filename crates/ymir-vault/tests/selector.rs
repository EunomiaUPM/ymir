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

use ymir_config::traits::{ConnectionConfigTrait, VaultConfigTrait};
use ymir_config::types::{ConnectionConfig, VaultConfig};
use ymir_vault::VaultSelector;

struct Flags(ConnectionConfig, VaultConfig);

impl Flags {
    fn new(is_prod: bool, is_vault_real: bool) -> Self {
        Self(ConnectionConfig { is_prod, is_vault_real, has_proxy: false }, VaultConfig::default())
    }
}

impl ConnectionConfigTrait for Flags {
    fn connection(&self) -> &ConnectionConfig {
        &self.0
    }
}

impl VaultConfigTrait for Flags {
    fn vault(&self) -> &VaultConfig {
        &self.1
    }
}

/// Production may run on the file vault (edge devices); it only warns.
#[test]
fn production_on_file_vault_is_allowed() {
    let vault = VaultSelector::select(&Flags::new(true, false)).expect("file vault");
    assert!(!vault.keeps_secrets_safe());
}
