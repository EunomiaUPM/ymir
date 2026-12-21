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

use serde_json::{Value, json};
use ymir_core::types::participants::ParticipantType;
use ymir_gnap::grant_request::client::{Client, ClientKey, KeyProof};

fn client(display: Option<Value>) -> Client {
    Client {
        key: ClientKey::cert(KeyProof::HttpSig, "cert".to_string()),
        class_id: Some("FederatedCatalog".to_string()),
        display,
    }
}

#[test]
fn a_client_that_claims_nothing_is_an_agent() {
    assert_eq!(
        client(None).claimed_participant_type(),
        ParticipantType::Agent
    );
    let display = Some(json!({ "name": "x" }));
    assert_eq!(
        client(display).claimed_participant_type(),
        ParticipantType::Agent
    );
}

#[test]
fn a_client_can_claim_to_be_a_catalog() {
    for claim in ["Catalog", "catalog"] {
        let display = Some(json!({ "participant_type": claim }));
        assert_eq!(
            client(display).claimed_participant_type(),
            ParticipantType::Catalog
        );
    }
}

#[test]
fn a_client_cannot_claim_to_be_the_authority() {
    for claim in [json!("Authority"), json!("nonsense"), json!(3)] {
        let display = Some(json!({ "participant_type": claim }));
        assert_eq!(
            client(display).claimed_participant_type(),
            ParticipantType::Agent
        );
    }
}

#[test]
fn the_claim_comes_from_the_request_json() {
    let client: Client = serde_json::from_value(json!({
        "key": { "proof": "httpsig", "cert": "cert" },
        "class_id": "FederatedCatalog",
        "display": { "participant_type": "Catalog" }
    }))
    .expect("client");
    assert_eq!(client.claimed_participant_type(), ParticipantType::Catalog);
}
