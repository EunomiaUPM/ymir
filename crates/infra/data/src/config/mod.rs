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

//! The `db` section of an agent's config and the Postgres credentials kept in the vault.

mod db;
mod db_secrets;
mod db_trait;
mod engine_trait;
mod postgres;
mod sqlite;

pub use db::DatabaseConfig;
pub use db_secrets::{DB_CREDENTIALS, DbSecrets};
pub use db_trait::DatabaseConfigTrait;
pub use engine_trait::EngineConfigTrait;
pub use postgres::PostgresConfig;
pub use sqlite::SqliteConfig;
