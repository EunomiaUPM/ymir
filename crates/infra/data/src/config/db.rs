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

use serde::{Deserialize, Serialize};
use ymir_core::errors::Outcome;
use ymir_vault::VaultTrait;

use super::{DB_CREDENTIALS, DatabaseConfigTrait, EngineConfigTrait, PostgresConfig, SqliteConfig};

/// The `db` section: the engine (`engine: postgres` or `engine: sqlite`) and where it is.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "engine", rename_all = "lowercase")]
pub enum DatabaseConfig {
    Postgres(PostgresConfig),
    Sqlite(SqliteConfig),
}

impl DatabaseConfig {
    /// Its connection URL; for Postgres, with the credentials read from `vault`.
    pub async fn url(&self, vault: &dyn VaultTrait) -> Outcome<String> {
        Ok(match self {
            Self::Postgres(postgres) => postgres.url(&vault.read(&DB_CREDENTIALS).await?),
            Self::Sqlite(sqlite) => sqlite.url(&()),
        })
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self::Postgres(PostgresConfig {
            host: "localhost".to_string(),
            port: 5432,
            name: "postgres".to_string(),
        })
    }
}

impl DatabaseConfigTrait for DatabaseConfig {
    fn db(&self) -> &DatabaseConfig {
        self
    }
}
