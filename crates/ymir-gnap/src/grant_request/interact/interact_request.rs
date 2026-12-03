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
// Built from a stored interaction by `interaction::Model::interact_request` (ymir::data).
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InteractRequest {
    pub start: Vec<InteractStart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish: Option<FinishCallback>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hints: Option<String>,
}

impl InteractRequest {
    // pub fn new(model: interaction::Model) -> Self {
    //     let finish = FinishCallback {
    //         method: model.method,
    //         uri: Some(model.callback_uri.to_string()),
    //         nonce: model.client_nonce,
    //         hash_method: Some(model.hash_method),
    //     };
    //
    //     Self {
    //         start: model.start,
    //         finish: Some(finish),
    //         hints: model.hints,
    //     }
    // }
}
