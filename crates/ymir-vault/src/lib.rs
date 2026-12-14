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

//! The agent's secrets: database and wallet credentials, its own key and certificate, and the
//! domain certificate for HTTPS. Kept in HashiCorp Vault ([`HashiCorpVault`]) or, in development,
//! in files ([`FileVault`]); [`VaultSelector`] picks one from the config.

mod errors;
mod file;
mod has_vault;
mod hashicorp;
mod seed;
mod selector;
mod text_secret;
mod vault_trait;

pub use errors::{VaultError, VaultErrors};
pub use file::FileVault;
pub use has_vault::HasVault;
pub use hashicorp::HashiCorpVault;
pub use seed::SeedFile;
pub use selector::VaultSelector;
pub use text_secret::TextSecret;
pub use vault_trait::VaultTrait;
