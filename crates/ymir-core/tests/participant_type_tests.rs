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

//! Participant types: their text form, as stored and as given in filters.

use std::str::FromStr;

use ymir_core::types::participants::ParticipantType;

#[test]
fn catalog_round_trips_through_text_and_json() {
    assert_eq!(ParticipantType::Catalog.to_string(), "Catalog");
    assert_eq!(
        ParticipantType::from_str("catalog").unwrap(),
        ParticipantType::Catalog
    );
    assert_eq!(
        ParticipantType::from_str("Catalogs").unwrap(),
        ParticipantType::Catalog
    );
    assert_eq!(
        serde_json::to_value(ParticipantType::Catalog).unwrap(),
        "Catalog"
    );
    let parsed: ParticipantType = serde_json::from_value(serde_json::json!("Catalog")).unwrap();
    assert_eq!(parsed, ParticipantType::Catalog);
}

#[test]
fn every_type_parses_back_from_its_text() {
    for kind in [
        ParticipantType::Agent,
        ParticipantType::Authority,
        ParticipantType::Catalog,
        ParticipantType::All,
    ] {
        assert_eq!(ParticipantType::from_str(&kind.to_string()).unwrap(), kind);
    }
    assert!(ParticipantType::from_str("wallet").is_err());
}
