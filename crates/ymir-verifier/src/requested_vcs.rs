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
use ymir_core::config::editable::EditableTrait;
use ymir_vc::types::VcRequirement;

/// The credentials asked for, every entry: a type, `[A, B]` (any one), or `one_of` options (an
/// option of several types needs all of them). Editable at runtime.
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default)]
pub struct RequestedVcs {
    pub vcs_requested: Vec<VcRequirement>,
}

impl EditableTrait for RequestedVcs {}
