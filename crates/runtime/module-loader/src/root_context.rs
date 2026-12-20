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

//! Process-wide infrastructure built once at the composition root and injected into every module.

use std::sync::Arc;

#[cfg(feature = "sea-orm")]
use sea_orm::DatabaseConnection;
#[cfg(feature = "redis")]
use ymir_cache::entity::{CACHE_CREDENTIALS, CacheSecrets};
use ymir_core::errors::Outcome;
use ymir_core::types::TextSecret;
#[cfg(feature = "sea-orm")]
use ymir_data::config::DatabaseConfigTrait;
#[cfg(feature = "sea-orm")]
use ymir_data::repo::sea_orm::connect_pool;
use ymir_oauth::token_validator::{OauthTokenValidatorTrait, SERVICE_TOKEN, ServiceTokenValidator};
use ymir_vault::VaultTrait;

use crate::config::RootConfigTrait;

/// One vault, one token validator and, with `sea-orm`, one DB pool for the whole process.
#[derive(Clone)]
pub struct RootContext {
    pub vault: Arc<dyn VaultTrait>,
    #[cfg(feature = "sea-orm")]
    pub db: DatabaseConnection,
    pub validator: Arc<dyn OauthTokenValidatorTrait>,
    /// Whether the config file wins over the saved editable sections (`start --overwrite-config`).
    pub overwrite_config: bool,
}

impl RootContext {
    /// Builds the validator (behind the vault's service token, if any) and, with `sea-orm`, the DB.
    pub async fn connect(
        config: &impl RootConfigTrait,
        vault: Arc<dyn VaultTrait>,
    ) -> Outcome<Self> {
        #[cfg(feature = "sea-orm")]
        let db = Self::open_database(config, &*vault).await?;
        let service_token = service_token(&*vault).await;
        let validator = ServiceTokenValidator::wrap(
            config.token_validator(config.is_prod())?,
            service_token.as_ref().map(TextSecret::text),
        )?;
        Ok(Self {
            validator,
            vault,
            #[cfg(feature = "sea-orm")]
            db,
            overwrite_config: false,
        })
    }

    /// The database pool; for Postgres, with the credentials in the vault.
    #[cfg(feature = "sea-orm")]
    pub async fn open_database(
        config: &impl DatabaseConfigTrait,
        vault: &dyn VaultTrait,
    ) -> Outcome<DatabaseConnection> {
        connect_pool(config.db().url(vault).await?).await
    }

    /// The Redis credentials in the vault; `None`, and Redis without authentication, when there are none.
    #[cfg(feature = "redis")]
    pub async fn cache_secrets(&self) -> Option<CacheSecrets> {
        match self.vault.read(&CACHE_CREDENTIALS).await {
            Ok(secrets) => Some(secrets),
            Err(e) => {
                tracing::info!(reason = %e, "No Redis credentials in the vault, without authentication");
                None
            }
        }
    }
}

/// The service token in the vault; `None`, and no service token, when it cannot be read.
async fn service_token(vault: &dyn VaultTrait) -> Option<TextSecret> {
    match vault.read(&SERVICE_TOKEN).await {
        Ok(token) => Some(token),
        Err(e) => {
            tracing::warn!(reason = %e, "No service token in the vault, only user tokens accepted");
            None
        }
    }
}
