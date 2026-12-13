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

use ymir_core::errors::Outcome;
use ymir_vault::VaultTrait;
use sea_orm::DatabaseConnection;
use ymir_data::repo::sea_orm::connect_pool;

use ymir_config::traits::{
    ConnectionConfigTrait, DatabaseConfigTrait, EventsConfigTrait, OauthConfigTrait,
};
use ymir_config::types::{CommonConfig, DbSecrets, EventNodeIdentity, EventsConfig};
use ymir_oauth::OauthConfigValidator;
use ymir_oauth::token_validator::OauthTokenValidatorTrait;
use ymir_http::telemetry::Telemetry;

/// One vault, one DB pool, one token validator and event pipeline settings for the whole process.
#[derive(Clone)]
pub struct RootContext {
    pub vault: Arc<dyn VaultTrait>,
    pub db: DatabaseConnection,
    pub validator: Arc<dyn OauthTokenValidatorTrait>,
    pub events_config: EventsConfig,
    pub node_identity: Arc<EventNodeIdentity>,
}

impl RootContext {
    /// Opens the database through the vault, validates event config and builds the validator.
    pub async fn connect(common: &CommonConfig, vault: Arc<dyn VaultTrait>) -> Outcome<Self> {
        common.events().validate()?;
        let secrets: DbSecrets = vault.read(&vault.config().paths.db).await?;
        let db = connect_pool(common.get_full_db_url(&secrets)).await?;
        let events_config = common.events().clone();
        let default_service = Telemetry::service_name().unwrap_or_else(|| "ymir-agent".to_string());
        let node_identity = Arc::new(EventNodeIdentity::from_config(&events_config, &default_service));
        Ok(Self {
            validator: common.oauth().validator(common.connection().is_prod)?,
            vault,
            db,
            events_config,
            node_identity,
        })
    }
}
