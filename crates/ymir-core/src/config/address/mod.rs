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


//! Where an agent is served, and each peer it calls: [`ApiAddress`] (hosts and API version).

mod address_trait;
mod api_address;
mod host;
mod host_set;
mod host_set_trait;
mod host_trait;
mod transport;

pub use address_trait::AddressConfigTrait;
pub use api_address::ApiAddress;
pub use host::HostConfig;
pub use host_set::HostSetConfig;
pub use host_set_trait::HostSetConfigTrait;
pub use host_trait::HostConfigTrait;
pub use transport::Transport;
