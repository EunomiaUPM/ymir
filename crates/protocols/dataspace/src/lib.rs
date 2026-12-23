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

//! What our data space defines over ymir: its credential types, the kinds of participant, the list its
//! authority publishes of them and, with `entities`, the records of the participants an agent knows and of who sees them.

#[cfg(feature = "entities")]
pub mod entities;
mod participant_list;
mod participant_type;
pub mod vc_types;

pub use participant_list::{DspEndpoint, ListedParticipant, PARTICIPANT_LIST_PATH};
pub use participant_type::ParticipantType;
