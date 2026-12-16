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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */


//! Where the agent's own key and certificate are kept in the vault. Its issuer and verifier sign
//! with the key, the wallet registers it, and the keystore replaces both at runtime.

use ymir_core::types::{SecretPath, TextSecret};

use crate::keys::KeyPem;

pub const IDENTITY_PRIVATE_KEY: SecretPath<KeyPem> = SecretPath::new("identity/private_key");
pub const IDENTITY_PUBLIC_KEY: SecretPath<KeyPem> = SecretPath::new("identity/public_key");
pub const IDENTITY_CERT: SecretPath<TextSecret> = SecretPath::new("identity/cert");
