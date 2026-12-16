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

/// A database engine of the `db` section: what it needs to connect and how it builds its URL.
pub trait EngineConfigTrait {
    /// What the URL needs besides the config (Postgres: the credentials in the vault).
    type Credentials;

    /// Its connection URL.
    fn url(&self, credentials: &Self::Credentials) -> String;
}
