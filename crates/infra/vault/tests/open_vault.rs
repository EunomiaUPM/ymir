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

use ymir_vault::config::{VaultConfig, VaultConfigTrait};

/// Production may run on the file vault (edge devices); it only warns.
#[test]
fn production_on_file_vault_is_allowed() {
    let vault = VaultConfig::default().open_vault(true).expect("file vault");
    assert!(!vault.keeps_secrets_safe());
}
