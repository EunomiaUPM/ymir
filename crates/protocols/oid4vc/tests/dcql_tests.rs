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

use ymir_oid4vc::verification::{CredentialQuery, DcqlQuery};
use ymir_vc::types::VcType;

/// The membership credential of our data space (ymir-dataspace), named here so the test does not
/// depend on that crate.
const PARTICIPANT: VcType = VcType::from_static("DataSpaceParticipant");

/// The query for a type is a single required `jwt_vc_json` credential with that type.
#[test]
fn builds_one_query_per_type() {
    let query = DcqlQuery::for_types(&[
        PARTICIPANT.into(),
        VcType::from_static("gx:LabelCredential").into(),
    ]);
    let json = serde_json::to_value(&query).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "credentials": [
                { "id": "DataSpaceParticipant", "format": "jwt_vc_json",
                  "meta": { "type_values": [["DataSpaceParticipant"]] } },
                { "id": "gx_LabelCredential", "format": "jwt_vc_json",
                  "meta": { "type_values": [["gx:LabelCredential"]] } }
            ]
        })
    );
    let back: DcqlQuery = serde_json::from_value(json).unwrap();
    assert_eq!(back, query);
    assert!(back.credentials[0].require_cryptographic_holder_binding);
}

/// A credential matches when it holds every type of some set, whatever else it holds.
#[test]
fn matches_type_sets() {
    let query = CredentialQuery::for_type(&PARTICIPANT);
    let types = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert!(query.matches_types(&types(&["VerifiableCredential", "DataSpaceParticipant"])));
    assert!(!query.matches_types(&types(&["VerifiableCredential"])));
}
