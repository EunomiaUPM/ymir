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

use std::borrow::Cow;

use ymir_core::config::address::{AddressConfigTrait, Transport};

use super::{WalletConfig, WalletInstance};

/// Shared behavior for component managers overseeing user wallet instance states.
pub trait WalletConfigTrait {
    // ===== EXTRACTION ANCHORS ====================================================================

    /// Returns a backing reference to the root wallet configuration model.
    fn wallet_config(&self) -> &WalletConfig;

    // ===== METRIC ROUTING QUERIES ================================================================

    /// The base URL of the wallet's HTTP API (`<host>/api/<version>`).
    fn wallet_api_url(&self) -> String {
        self.wallet_config().api.base_url(Transport::Http)
    }

    /// The URL of `route` in the wallet's HTTP API, with `params` in its `{…}` segments, in order
    /// and percent-encoded (an id may hold `/`).
    fn wallet_endpoint(&self, route: &str, params: &[&str]) -> String {
        let mut params = params.iter();
        let path: Vec<Cow<str>> = route
            .split('/')
            .map(|segment| {
                let param = segment.starts_with('{').then(|| params.next()).flatten();
                param.map_or_else(|| segment.into(), |value| urlencoding::encode(value))
            })
            .collect();
        format!("{}{}", self.wallet_api_url(), path.join("/"))
    }

    /// Which wallet the agent talks to.
    fn wallet_instance(&self) -> &WalletInstance {
        &self.wallet_config().wallet
    }
}
