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

use serde::{Deserialize, Serialize};
use ymir_data::entities::wallet::did;

/// What `GET /info` answers: where the wallet is, the DID in use and every DID it holds.
#[derive(Deserialize, Serialize, PartialEq, Clone, Debug)]
pub struct WalletInfo {
    /// The wallet's API.
    pub url: String,
    /// The DID the agent signs with now.
    pub did: String,
    pub dids: Vec<did::Model>,
}
