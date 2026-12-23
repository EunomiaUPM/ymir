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

//! The hash that closes an interaction (RFC 9635 §4.2.3).

use ymir_gnap::finish::{CallbackBody, InteractionSecrets, interaction_hash};
use ymir_gnap::grant_request::interact::HashMethod;

const CLIENT_NONCE: &str = "VJLO6A4CATR0KRO";
const AS_NONCE: &str = "MBDOFXG4Y5CVJCX821LH";
const INTERACT_REF: &str = "4IFWWIKYB2PQ6U56NL1";
const ENDPOINT: &str = "https://server.example.com/tx";

fn hash(method: &str) -> Option<String> {
    let method: HashMethod = method.parse().unwrap();
    interaction_hash(&method, CLIENT_NONCE, AS_NONCE, INTERACT_REF, ENDPOINT).ok()
}

/// The example of the RFC, with the default method.
#[test]
fn it_is_the_one_of_the_rfc() {
    let expected = "x-gguKWTj8rQf7d7i3w3UhzvuJ5bpOlKyAlVpLxBffY";
    assert_eq!(hash("sha-256").as_deref(), Some(expected));
    assert_eq!(hash("SHA-256"), hash("sha-256"));
}

#[test]
fn another_method_gives_another_hash_or_none() {
    assert_eq!(hash("sha-512").unwrap().len(), 86);
    assert_ne!(hash("sha-384"), hash("sha-512"));
    assert_eq!(hash("sha3-512"), None);
}

#[test]
fn the_as_makes_up_new_values_each_time() {
    let new = || InteractionSecrets::new(&HashMethod::Sha256, CLIENT_NONCE, ENDPOINT).unwrap();
    let (one, other) = (new(), new());
    assert_ne!(one.as_nonce, other.as_nonce);
    assert_ne!(one.interact_ref, other.interact_ref);

    // The client gets to the same hash with what it is sent.
    let own = interaction_hash(
        &HashMethod::Sha256,
        CLIENT_NONCE,
        &one.as_nonce,
        &one.interact_ref,
        ENDPOINT,
    );
    assert_eq!(own.unwrap(), one.hash);
}

#[test]
fn a_callback_is_an_approval_or_a_rejection() {
    let read = |json: &str| serde_json::from_str::<CallbackBody>(json);
    let approved = read(r#"{"interact_ref":"r","hash":"h"}"#).unwrap();
    assert!(matches!(approved, CallbackBody::Approved(_)));
    let rejected = read(r#"{"rejected":"no"}"#).unwrap();
    assert!(matches!(rejected, CallbackBody::Rejected(_)));
    // Without its hash it could come from anyone.
    assert!(read(r#"{"interact_ref":"r"}"#).is_err());
}
