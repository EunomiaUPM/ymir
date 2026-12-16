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

use super::{FinishCallback, InteractStart};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// RFC 9635 §2.5. Built by `entities::sent_interaction::Model::interact_request`.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InteractRequest {
    pub start: Vec<InteractStart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish: Option<FinishCallback>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// An object (RFC 9635 §2.5.3), e.g. `{"ui_locales": ["es"]}`.
    pub hints: Option<Value>,
}
