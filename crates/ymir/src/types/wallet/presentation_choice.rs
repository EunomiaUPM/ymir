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

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The credentials chosen for a presentation: per credential query id, the ids of the stored
/// credentials that answer it. Queries left out are not answered.
pub type PresentationChoice = BTreeMap<String, Vec<String>>;

/// The body of a wallet's `vp/present` and `vp/preview`: the request and, optionally, what the
/// holder chose; without it the wallet chooses.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PresentRequest {
    pub uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<PresentationChoice>,
}

/// What the wallet holds for a request, and what it presents unless told otherwise.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PresentationPreview {
    /// Per credential query id, the stored credentials that answer it and can be presented,
    /// newest first.
    pub available: BTreeMap<String, Vec<HeldCredential>>,
    /// What the wallet presents when nothing is chosen; none when it cannot present.
    pub default: Option<PresentationChoice>,
    /// Why it cannot present, when it cannot.
    pub missing: Option<String>,
}

/// A stored credential, by its id and the types of its document.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HeldCredential {
    pub id: String,
    pub types: Vec<String>,
}
