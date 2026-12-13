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

use crate::traits::{
    ApiConfigTrait, ConnectionConfigTrait, DatabaseConfigTrait, EventsConfigTrait, HostsConfigTrait,
    OauthConfigTrait, VaultConfigTrait,
};
use crate::types::{
    ApiConfig, CommonHostsConfig, ConnectionConfig, DatabaseConfig, EventsConfig, OauthConfig,
    VaultConfig,
};
use serde::{Deserialize, Serialize};

/// Hosts, database, API, connection flags, vault paths, event pipeline and auth settings every
/// agent embeds.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct CommonConfig {
    hosts: CommonHostsConfig,
    db: DatabaseConfig,
    api: ApiConfig,
    connection: ConnectionConfig,
    vault: VaultConfig,
    oauth: OauthConfig,
    events: EventsConfig,
}

impl HostsConfigTrait for CommonConfig {
    fn hosts(&self) -> &CommonHostsConfig {
        &self.hosts
    }
}

impl DatabaseConfigTrait for CommonConfig {
    fn db(&self) -> &DatabaseConfig {
        &self.db
    }
}

impl ConnectionConfigTrait for CommonConfig {
    fn connection(&self) -> &ConnectionConfig {
        &self.connection
    }
}

impl VaultConfigTrait for CommonConfig {
    fn vault(&self) -> &VaultConfig {
        &self.vault
    }
}

impl OauthConfigTrait for CommonConfig {
    fn oauth(&self) -> &OauthConfig {
        &self.oauth
    }
}

impl ApiConfigTrait for CommonConfig {
    fn api(&self) -> &ApiConfig {
        &self.api
    }
}

impl EventsConfigTrait for CommonConfig {
    fn events(&self) -> &EventsConfig {
        &self.events
    }
}
