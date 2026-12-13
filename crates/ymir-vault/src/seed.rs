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

//! Seeding (`VaultTrait::seed_all`/`seed_missing`): at setup, files of `seed_dir` go into the
//! vault, each to its path. Each agent says which ([`SeedFile::common`] by default). A `.example` stands in for a missing real file (the
//! repos ship only examples), with a warning.

use std::path::{Path, PathBuf};

use serde_json::Value;
use tracing::{info, warn};

use ymir_config::types::VaultPaths;
use ymir_core::errors::Outcome;
use ymir_core::utils::{read, read_json};
use ymir_crypto::keys::KeyPem;

use crate::text_secret::TextSecret;
use crate::vault_trait::VaultTrait;

/// How a seed file becomes a secret.
#[derive(Clone, Copy, Debug)]
enum Format {
    /// Kept as it is.
    Json,
    /// A PEM certificate, as a [`TextSecret`].
    Text,
    /// A PEM key, checked and kept as a `KeyPem`.
    PrivateKey,
    PublicKey,
}

/// A file of `seed_dir` and the vault path it goes to; the setup fails without it unless
/// [`optional`](Self::optional).
#[derive(Clone, Debug)]
pub struct SeedFile {
    file: String,
    path: String,
    format: Format,
    required: bool,
}

impl SeedFile {
    fn new(file: &str, path: &str, format: Format) -> Self {
        Self { file: file.to_string(), path: path.to_string(), format, required: true }
    }

    pub fn json(file: &str, path: &str) -> Self {
        Self::new(file, path, Format::Json)
    }

    pub fn text(file: &str, path: &str) -> Self {
        Self::new(file, path, Format::Text)
    }

    pub fn private_key(file: &str, path: &str) -> Self {
        Self::new(file, path, Format::PrivateKey)
    }

    pub fn public_key(file: &str, path: &str) -> Self {
        Self::new(file, path, Format::PublicKey)
    }

    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }

    /// What ymir's crates read: database, wallet, the agent's identity, and the domain
    /// certificate (only for HTTPS without a proxy).
    pub fn common(paths: &VaultPaths) -> Vec<SeedFile> {
        vec![
            Self::json("secrets/db.json", &paths.db),
            Self::json("secrets/wallet.json", &paths.wallet).optional(),
            Self::private_key("secrets/private_key.pem", &paths.identity.private_key),
            Self::public_key("secrets/public_key.pem", &paths.identity.public_key),
            Self::text("secrets/cert.pem", &paths.identity.cert),
            Self::text("config/tls-fullchain.pem", &paths.tls.cert).optional(),
            Self::text("config/tls-key.pem", &paths.tls.key).optional(),
        ]
    }

    fn load(&self, file: &Path) -> Outcome<Value> {
        Ok(match self.format {
            Format::Json => read_json(file)?,
            Format::Text => serde_json::to_value(TextSecret::new(read(file)?))?,
            Format::PrivateKey => serde_json::to_value(KeyPem::priv_from_pem(&read(file)?)?)?,
            Format::PublicKey => serde_json::to_value(KeyPem::pub_from_pem(&read(file)?)?)?,
        })
    }
}

/// Reads every file first, so a missing one fails before anything is written.
pub(crate) async fn seed<V: VaultTrait + ?Sized>(
    vault: &V,
    seeds: &[SeedFile],
    overwrite: bool,
) -> Outcome<()> {
    let dir = Path::new(&vault.config().seed_dir);
    let mut secrets = Vec::new();
    for seed in seeds {
        let file = or_example(&dir.join(&seed.file));
        if !file.exists() && !seed.required {
            warn!(file = %file.display(), "Seed file not found, skipped");
            continue;
        }
        secrets.push((&seed.path, seed.load(&file)?));
    }
    vault.prepare().await?;
    for (path, secret) in secrets {
        if !overwrite && vault.read_value(path).await.is_ok() {
            info!(secret = %path, "Already in the vault, kept");
            continue;
        }
        vault.write_value(path, secret).await?;
    }
    Ok(())
}

/// `path`, or `path.example` when only the example exists.
fn or_example(path: &Path) -> PathBuf {
    if path.exists() {
        return path.to_path_buf();
    }
    let mut example = path.as_os_str().to_owned();
    example.push(".example");
    let example = PathBuf::from(example);
    if example.exists() {
        warn!(file = %path.display(), "Not found; using its .example");
        return example;
    }
    path.to_path_buf()
}
