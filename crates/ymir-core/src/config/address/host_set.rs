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

use super::{HostConfig, HostSetConfigTrait};

/// The hosts of an address, one per transport. Other transports (GraphQL…) are added here and in
/// [`Transport`](super::Transport).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct HostSetConfig {
    /// Primary entry endpoint managing standard Web interactions.
    pub http: HostConfig,
    /// Complementary endpoint handling low-latency high-throughput internal RPC tasks.
    pub grpc: Option<HostConfig>,
}

impl HostSetConfigTrait for HostSetConfig {
    fn hosts(&self) -> &HostSetConfig {
        self
    }
}
