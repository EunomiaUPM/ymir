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

mod api_trait;
mod common_trait;
mod config_loader;
mod connection_trait;
mod db_trait;
mod did_trait;
mod events_trait;
mod hosts_trait;
mod oauth_trait;
mod vault_trait;
mod verify_req_trait;
mod wallet_trait;

pub use api_trait::ApiConfigTrait;
pub use common_trait::CommonConfigTrait;
pub use config_loader::ConfigLoader;
pub use connection_trait::ConnectionConfigTrait;
pub use db_trait::DatabaseConfigTrait;
pub use did_trait::DidConfigTrait;
pub use events_trait::EventsConfigTrait;
pub use hosts_trait::{HostsConfigTrait, SingleHostTrait};
pub use oauth_trait::OauthConfigTrait;
pub use vault_trait::VaultConfigTrait;
pub use verify_req_trait::VerifyReqConfigTrait;
pub use wallet_trait::WalletConfigTrait;
