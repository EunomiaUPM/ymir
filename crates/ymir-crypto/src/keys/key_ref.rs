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

#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};

/// Where a key is kept: its vault path (`internal`) and its DID URL fragment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
pub struct KeyRef {
    internal: String,
    fragment: String,
}

impl KeyRef {
    pub fn new(internal: impl Into<String>, fragment: impl Into<String>) -> Self {
        Self {
            internal: internal.into(),
            fragment: fragment.into(),
        }
    }
    pub fn internal(&self) -> &str {
        &self.internal
    }
    pub fn fragment(&self) -> &str {
        &self.fragment
    }
}
