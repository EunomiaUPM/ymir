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

//! The issuance build context as stored: the participant type the holder claimed survives the
//! round trip, and contexts stored before the field existed still load.

use serde_json::json;
use ymir_core::types::participants::ParticipantType;
use ymir_oid4vc::issuance::build_ctx::BuildCtx;

#[test]
fn participant_type_round_trips() {
    let ctx = BuildCtx::base("FederatedCatalog", None).participant_type(ParticipantType::Catalog);

    let stored = serde_json::to_value(&ctx).unwrap();
    assert_eq!(stored["participant_type"], "Catalog");
    let loaded: BuildCtx = serde_json::from_value(stored).unwrap();
    assert_eq!(loaded.participant_type, Some(ParticipantType::Catalog));
}

#[test]
fn context_stored_without_the_type_still_loads() {
    let old = json!({
        "subject_name": "Provider",
        "holder_did": "did:web:provider",
        "cert": null,
        "vcs": [],
        "claims": null
    });

    let loaded: BuildCtx = serde_json::from_value(old).unwrap();

    assert_eq!(loaded.participant_type, None);
    assert!(serde_json::to_value(&loaded)
        .unwrap()
        .get("participant_type")
        .is_none());
}
