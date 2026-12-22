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

//! The credential types our data space defines, and their subjects.

use serde::{Deserialize, Serialize};
use ymir_vc::types::VcType;

use crate::ParticipantType;

/// `DataSpaceParticipant`: membership of the data space, issued by its authority.
pub const PARTICIPANT: VcType = VcType::from_static("DataSpaceParticipant");
/// `DataSpacePremium`.
pub const PREMIUM: VcType = VcType::from_static("DataSpacePremium");
/// `DataSpaceCatalog`: a catalog of the data space (e.g. a Federated Catalog), granted by its
/// authority; whoever holds it is registered as a `Catalog`.
pub const CATALOG: VcType = VcType::from_static("DataSpaceCatalog");

/// The kind of participant a credential makes its holder, if any: only the catalog one does. One
/// that makes none leaves the holder as it was.
pub fn participant_type(vc_type: &VcType) -> Option<ParticipantType> {
    match *vc_type == CATALOG {
        true => Some(ParticipantType::Catalog),
        false => None,
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DataSpaceParticipant {
    pub id: String,
    pub nickname: String,
}
