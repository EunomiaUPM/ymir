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

use crate::access_token::BoundToken;

/// RFC 9635 §3.1.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Continuation {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait: Option<u64>,
    pub access_token: BoundToken,
}

impl Continuation {
    pub fn new(uri: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            uri: uri.into(),
            wait: None,
            access_token: BoundToken::new(token),
        }
    }
}
