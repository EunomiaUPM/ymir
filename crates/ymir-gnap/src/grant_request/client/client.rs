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
use serde_json::Value;
use ymir_core::types::participants::ParticipantType;

use super::ClientKey;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Client {
    pub key: ClientKey,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<Value>,
}

impl Client {
    /// The participant type the client claims in `display`, as in
    /// `"display": {"participant_type": "Catalog"}`. Only `Catalog` can be claimed: no claim, an
    /// unknown type or any other one (the authority) leaves the client an `Agent`.
    pub fn claimed_participant_type(&self) -> ParticipantType {
        self.display
            .as_ref()
            .and_then(|display| display.get("participant_type"))
            .and_then(Value::as_str)
            .and_then(|claim| claim.parse::<ParticipantType>().ok())
            .filter(|claimed| matches!(claimed, ParticipantType::Catalog))
            .unwrap_or(ParticipantType::Agent)
    }
}
