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

//! A grant request, as other implementations write it.

use serde_json::{Value, json};
use ymir_crypto::keys::KeyMaterial;
use ymir_gnap::grant_request::client::KeyProof;
use ymir_gnap::grant_request::interact::{FinishMethod, HashMethod, InteractStart};
use ymir_gnap::grant_request::{GrantRequest, GrantRequestKind};

fn request() -> Value {
    json!({
        "access_token": { "access": [{ "type": "https://w3id.org/gnap4ds/catalog", "locations": ["https://p.test"] }] },
        "client": {
            "key": { "proof": "httpsig", "jwk": { "kty": "OKP", "kid": "k" } },
            "class_id": "ds-agent",
            "display": { "name": "ACME", "uri": "https://acme.test" },
        },
        "interact": {
            "start": ["oid4vp"],
            "finish": { "method": "push", "uri": "https://c.test/cb", "nonce": "n", "hash_method": "sha-256" },
        },
    })
}

#[test]
fn it_is_written_as_it_was_read() {
    let read: GrantRequest = serde_json::from_value(request()).unwrap();
    assert!(matches!(read.kind, GrantRequestKind::AccessToken { .. }));
    assert_eq!(read.client.key.proof, KeyProof::HttpSig);
    assert!(matches!(
        read.client.key.material,
        KeyMaterial::PublicKey(_)
    ));
    let interact = read.interact.as_ref().unwrap();
    assert_eq!(interact.start, [InteractStart::Oid4VP]);
    let finish = interact.finish.as_ref().unwrap();
    assert_eq!(finish.method, FinishMethod::Push);
    assert_eq!(finish.hash_method, Some(HashMethod::Sha256));
    assert_eq!(serde_json::to_value(&read).unwrap(), request());
}

#[test]
fn a_credential_request_is_told_from_a_token_one() {
    let mut credential = request();
    credential.as_object_mut().unwrap().remove("access_token");
    credential["credential_request"] =
        json!({ "credential_configurations": ["gx_VatID_jwt_vc_json"] });
    let read: GrantRequest = serde_json::from_value(credential.clone()).unwrap();
    let GrantRequestKind::CredentialRequest { credential_request } = &read.kind else {
        panic!("{read:?}")
    };
    let asked = &credential_request.credential_configurations[0];
    assert_eq!(asked.vc_type().as_str(), "gx:VatID");
    assert_eq!(serde_json::to_value(&read).unwrap(), credential);
}

#[test]
fn a_request_without_a_key_or_without_anything_to_ask_is_refused() {
    for missing in ["/client/key/jwk", "/client", "/access_token"] {
        let mut request = request();
        let (parent, member) = missing.rsplit_once('/').unwrap();
        let parent = request.pointer_mut(parent).unwrap();
        parent.as_object_mut().unwrap().remove(member);
        let read = serde_json::from_value::<GrantRequest>(request);
        assert!(read.is_err(), "{missing}");
    }
}

/// What the AS shows of a client, without its name, which goes apart.
#[test]
fn the_extra_fields_are_what_the_client_says() {
    let read: GrantRequest = serde_json::from_value(request()).unwrap();
    assert_eq!(read.client.name(), Some("ACME"));
    let extra = json!({ "class_id": "ds-agent", "uri": "https://acme.test" });
    assert_eq!(read.client.extra_fields(), extra);
}
