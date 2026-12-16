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
use ymir_core::errors::Outcome;
#[cfg(feature = "sea-orm")]
use ymir_data::config::DatabaseConfigTrait;
#[cfg(feature = "sea-orm")]
use ymir_data::repo::sea_orm::connect_pool;
use ymir_oauth::token_validator::OauthTokenValidatorTrait;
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
    /// Builds the validator and, with `sea-orm`, opens the database with the credentials in the vault.
    pub async fn connect(
        config: &impl RootConfigTrait,
        vault: Arc<dyn VaultTrait>,
    ) -> Outcome<Self> {
        #[cfg(feature = "sea-orm")]
        let db = Self::open_database(config, &*vault).await?;
        Ok(Self {
            validator: config.token_validator(config.is_prod())?,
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
}
