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

//! Request body for batch lookups by id: `{"ids": [...]}`.

use serde::{Deserialize, Serialize};
use urn::Urn;

/// Most ids a service accepts in one batch lookup.
pub const MAX_BATCH_IDS: usize = 100;

/// Ids to look up: URNs by default, `BatchRequests<String>` for plain ones.
#[derive(Debug, Deserialize, Serialize)]
pub struct BatchRequests<T = Urn> {
    pub ids: Vec<T>,
}
