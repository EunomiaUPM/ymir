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

use serde_json::Value;
use tracing::warn;

use super::TrustAnchor;
use crate::trustlist::StoredTrustList;

/// The anchors set by hand (a list of [`AnchorEntry`](super::AnchorEntry)) and those kept from the
/// EU trusted lists (a [`StoredTrustList`]), together; what does not parse is left out (logged).
pub fn assemble(manual: Option<&Value>, eu_list: Option<&Value>) -> Vec<TrustAnchor> {
    let mut anchors = manual.map(TrustAnchor::from_value).unwrap_or_default();
    if let Some(value) = eu_list {
        match serde_json::from_value::<StoredTrustList>(value.clone()) {
            Ok(list) => anchors.extend(TrustAnchor::from_entries(list.anchors)),
            Err(e) => {
                warn!(error = %e, "EU trusted lists kept are not readable; no anchors from them")
            }
        }
    }
    anchors
}
