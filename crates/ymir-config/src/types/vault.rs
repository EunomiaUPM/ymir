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

//! Where the agent's secrets are in the vault. The connection to the vault (`VAULT_ADDR`,
//! `VAULT_TOKEN`, its TLS) keeps HashiCorp's own variables.

use serde::{Deserialize, Serialize};

use crate::traits::VaultConfigTrait;

/// The `vault` block: the mount, the folder the setup fills it from, and each secret's path.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct VaultConfig {
    /// KV v2 mount.
    pub mount: String,
    /// Local folder with `config/` and `secrets/`, read by the setup to fill the vault.
    pub seed_dir: String,
    /// Where each secret is, relative to the mount.
    pub paths: VaultPaths,
}

/// Path of each secret, relative to the mount.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct VaultPaths {
    /// Database credentials.
    pub db: String,
    /// Wallet credentials.
    pub wallet: String,
    /// The agent's own key and certificate.
    pub identity: IdentityPaths,
    /// The domain certificate of the HTTPS server.
    pub tls: TlsPaths,
}

/// The agent's own key and certificate (in-app): signatures and federation; the keystore can
/// replace them at runtime.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct IdentityPaths {
    pub private_key: String,
    pub public_key: String,
    pub cert: String,
}

/// The domain certificate and its key, served by the HTTPS server.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct TlsPaths {
    pub cert: String,
    pub key: String,
}

impl Default for VaultConfig {
    fn default() -> Self {
        Self {
            mount: "secret".to_string(),
            seed_dir: "/app/vault".to_string(),
            paths: VaultPaths::default(),
        }
    }
}

impl Default for VaultPaths {
    fn default() -> Self {
        Self {
            db: "db".to_string(),
            wallet: "wallet".to_string(),
            identity: IdentityPaths::default(),
            tls: TlsPaths::default(),
        }
    }
}

impl Default for IdentityPaths {
    fn default() -> Self {
        Self {
            private_key: "identity/private_key".to_string(),
            public_key: "identity/public_key".to_string(),
            cert: "identity/cert".to_string(),
        }
    }
}

impl Default for TlsPaths {
    fn default() -> Self {
        Self {
            cert: "tls/cert".to_string(),
            key: "tls/key".to_string(),
        }
    }
}

impl VaultConfigTrait for VaultConfig {
    fn vault(&self) -> &VaultConfig {
        self
    }
}
