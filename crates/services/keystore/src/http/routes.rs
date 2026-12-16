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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

//! Paths of the keystore API, under `{api}/keystore`.

pub struct ParameterRoutes;

impl ParameterRoutes {
    pub const PREFIX: &'static str = "/parameters";
    pub const ROOT: &'static str = "/";
    pub const BY_KEY: &'static str = "/{*key}";
}

pub struct SecretRoutes;

impl SecretRoutes {
    pub const PREFIX: &'static str = "/secrets";
    pub const ROOT: &'static str = "/";
    pub const BY_KEY: &'static str = "/{*key}";
}

/// The agent's own parameters and secrets (owner `system`): root only.
pub struct SystemRoutes;

impl SystemRoutes {
    pub const PREFIX: &'static str = "/system";
}

/// The agent's editable config sections: root only.
pub struct LiveRoutes;

impl LiveRoutes {
    pub const PREFIX: &'static str = "/live";
    pub const SECTION: &'static str = "/{section}";
}

/// The agent's certificate and key: root only.
pub struct IdentityRoutes;

impl IdentityRoutes {
    pub const PREFIX: &'static str = "/identity";
}
