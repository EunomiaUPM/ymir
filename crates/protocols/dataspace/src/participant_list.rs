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

//! The participants of a data space, as its authority publishes them.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ParticipantType;

/// Where the authority publishes them, at the root of its host.
pub const PARTICIPANT_LIST_PATH: &str = "/.well-known/participants";

/// A participant whose membership is in force: what anyone needs to reach it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ListedParticipant {
    pub participant_id: String,
    pub participant_nick: String,
    pub participant_type: ParticipantType,
    pub base_url: String,
    /// Not there until it has answered the authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dsp: Option<DspEndpoint>,
}

/// Where a participant speaks DSP.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DspEndpoint {
    pub base: String,
    /// The `protocolVersions` of its `/.well-known/dspace-version`.
    pub versions: Value,
}
