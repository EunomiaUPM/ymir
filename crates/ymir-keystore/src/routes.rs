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

//! Paths of the keystore API, under `{api}/keystore`.

pub mod parameters {
    pub const PREFIX: &str = "/parameters";
    pub const ROOT: &str = "/";
    pub const BY_KEY: &str = "/{*key}";
}

pub mod secrets {
    pub const PREFIX: &str = "/secrets";
    pub const ROOT: &str = "/";
    pub const BY_KEY: &str = "/{*key}";
}

/// The agent's own parameters and secrets (owner `system`): root only.
pub mod system {
    pub const PREFIX: &str = "/system";
}

/// The agent's runtime config: root only.
pub mod live {
    pub const PREFIX: &str = "/live";
}

/// The agent's certificate and key: root only.
pub mod identity {
    pub const PREFIX: &str = "/identity";
}
