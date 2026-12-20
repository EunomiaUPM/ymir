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

//! The secrets the boot reads (the domain certificate of the HTTPS server), and the seed files
//! `setup` puts into the vault by default.

#[cfg(feature = "redis")]
use ymir_cache::entity::CACHE_CREDENTIALS;
use ymir_core::types::{SecretPath, TextSecret};
use ymir_crypto::dids::{IDENTITY_CERT, IDENTITY_PRIVATE_KEY, IDENTITY_PUBLIC_KEY};
#[cfg(feature = "sea-orm")]
use ymir_data::config::{DB_CREDENTIALS, DatabaseConfig};
use ymir_module_loader::config::RootConfigTrait;
use ymir_oauth::token_validator::SERVICE_TOKEN;
use ymir_vault::SeedFile;

/// The domain certificate of the HTTPS server, with its chain.
pub const TLS_CERT: SecretPath<TextSecret> = SecretPath::new("tls/cert");
/// The key of [`TLS_CERT`].
pub const TLS_KEY: SecretPath<TextSecret> = SecretPath::new("tls/key");

/// What ymir's crates read: the database credentials (with `sea-orm`, for Postgres), those of
/// Redis (with `redis`, if there are), the agent's identity, the domain certificate (only for
/// HTTPS without a proxy) and the service token.
#[cfg_attr(not(feature = "sea-orm"), allow(unused_variables))]
pub fn default_seeds(config: &impl RootConfigTrait) -> Vec<SeedFile> {
    let mut seeds = Vec::new();
    #[cfg(feature = "sea-orm")]
    if matches!(config.db(), DatabaseConfig::Postgres(_)) {
        seeds.push(SeedFile::json("secrets/db.json", &DB_CREDENTIALS));
    }
    #[cfg(feature = "redis")]
    seeds.push(SeedFile::json("secrets/cache.json", &CACHE_CREDENTIALS).optional());
    seeds.extend([
        SeedFile::private_key("secrets/private_key.pem", &IDENTITY_PRIVATE_KEY),
        SeedFile::public_key("secrets/public_key.pem", &IDENTITY_PUBLIC_KEY),
        SeedFile::text("secrets/cert.pem", &IDENTITY_CERT),
        SeedFile::text("config/tls-fullchain.pem", &TLS_CERT).optional(),
        SeedFile::text("config/tls-key.pem", &TLS_KEY).optional(),
        SeedFile::text("secrets/service_token.txt", &SERVICE_TOKEN).optional(),
    ]);
    seeds
}
