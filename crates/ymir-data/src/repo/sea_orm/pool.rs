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

use std::time::Duration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use ymir_core::errors::{Errors, Outcome};

/// The process's database pool: pre-warmed, with the SQL of each query not logged.
pub async fn connect_pool(url: String) -> Outcome<DatabaseConnection> {
    let mut options = ConnectOptions::new(url);
    options
        .min_connections(2)
        .max_connections(25)
        .connect_timeout(Duration::from_secs(5))
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .max_lifetime(Duration::from_secs(1800))
        .sqlx_logging(false);
    Database::connect(options)
        .await
        .map_err(|e| Errors::db("Error connecting to database").with_source(e))
}
