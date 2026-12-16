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

use url::Url;
use ymir_oid4vc::verification::{
    AuthorizationRequest, RequestReference, ResolvedRequest, VerifierProof,
};

fn uri(client_id: &str, response_uri: &str) -> String {
    let query =
        r#"{"credentials":[{"id":"q","format":"jwt_vc_json","meta":{"type_values":[["T"]]}}]}"#;
    Url::parse_with_params(
        "openid4vp://authorize",
        [
            ("response_type", "vp_token"),
            ("client_id", client_id),
            ("response_mode", "direct_post"),
            ("response_uri", response_uri),
            ("nonce", "n-1"),
            ("state", "s-1"),
            ("dcql_query", query),
        ],
    )
    .unwrap()
    .to_string()
}

/// A request names its response URI as client and carries the query.
#[test]
fn reads_a_redirect_uri_request() {
    let target = "http://verifier/api/v1/verifier/verify/s-1";
    let resolved =
        ResolvedRequest::by_value(&uri(&format!("redirect_uri:{target}"), target)).unwrap();
    let request = &resolved.request;
    assert_eq!(request.response_uri, target);
    assert_eq!(request.state.as_deref(), Some("s-1"));
    assert_eq!(request.dcql_query.credentials[0].id, "q");
    assert_eq!(resolved.verifier, VerifierProof::Unsigned);
}

/// A request by reference names a DID client and where to fetch its Request Object.
#[test]
fn reads_a_request_by_reference() {
    let uri = Url::parse_with_params(
        "openid4vp://authorize",
        [
            ("client_id", "decentralized_identifier:did:web:verifier"),
            ("request_uri", "http://verifier/api/v1/verifier/request/s-1"),
            ("request_uri_method", "post"),
        ],
    )
    .unwrap()
    .to_string();

    let reference = RequestReference::parse(&uri).unwrap().unwrap();
    assert_eq!(reference.did(), "did:web:verifier");
    assert!(reference.post);

    let by_value = uri.replace("request_uri", "other");
    assert!(RequestReference::parse(&by_value).unwrap().is_none());
}

/// The client must be the response URI itself.
#[test]
fn refuses_a_client_other_than_the_response_uri() {
    let uri = uri(
        "redirect_uri:http://elsewhere",
        "http://verifier/verify/s-1",
    );
    assert!(AuthorizationRequest::parse(&uri).is_err());
}
