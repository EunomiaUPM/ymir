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

//! The answers of an AS: which one it is, and what the client does next.

use serde_json::{Value, json};
use ymir_core::errors::Errors;
use ymir_gnap::errors::GnapErrors;
use ymir_gnap::grant_response::{CredentialAnswer, ErrorCode, GrantResponse, TokenAnswer};

fn read(answer: Value) -> GrantResponse {
    serde_json::from_value(answer).unwrap()
}

fn continuation() -> Value {
    json!({ "uri": "https://as.test/continue/1", "access_token": { "value": "c" } })
}

fn token() -> Value {
    json!({ "access_token": { "value": "t", "access": [], "expires_in": 60 } })
}

fn offer() -> Value {
    json!({ "credential_response": { "credential_uri": "openid-credential-offer://x", "credential_type_config": [] } })
}

fn presentation() -> Value {
    json!({ "continue": continuation(), "interact": { "oid4vp": "openid4vp://x", "finish": "n" } })
}

#[test]
fn each_answer_to_a_token_request_is_told_apart() {
    let answer = |json| read(json).token_answer().unwrap();
    let granted = answer(token());
    assert!(matches!(granted, TokenAnswer::Granted(t) if t.value == "t"));
    let pending = answer(presentation());
    assert!(matches!(pending, TokenAnswer::Presentation(uri) if uri == "openid4vp://x"));
    let processing = answer(json!({ "continue": continuation() }));
    assert!(matches!(processing, TokenAnswer::Wait));
    let refused = answer(json!({ "error": "user_denied" }));
    assert!(matches!(refused, TokenAnswer::Refused(e) if *e.code() == ErrorCode::UserDenied));
}

#[test]
fn each_answer_to_a_credential_request_is_told_apart() {
    let answer = |json| read(json).credential_answer().unwrap();
    let offered = answer(offer());
    assert!(
        matches!(offered, CredentialAnswer::Offer(uri) if uri == "openid-credential-offer://x")
    );
    assert!(matches!(
        answer(presentation()),
        CredentialAnswer::Presentation(_)
    ));
    let processing = answer(json!({ "continue": continuation() }));
    assert!(matches!(processing, CredentialAnswer::Wait));
}

#[test]
fn an_answer_to_something_else_is_an_error() {
    assert!(read(offer()).token_answer().is_err());
    assert!(read(token()).credential_answer().is_err());
    let redirect = json!({ "redirect": "https://as.test/login" });
    let other_interaction = json!({ "continue": continuation(), "interact": redirect });
    assert!(read(other_interaction).token_answer().is_err());
}

/// RFC 9635 §3.6: an error can come with a way to go on, and it is still an error.
#[test]
fn an_error_that_can_continue_is_an_error() {
    let error = json!({ "code": "too_fast", "description": "wait" });
    let answer = read(json!({ "error": error, "continue": continuation() }));
    let GrantResponse::Error(error) = answer else {
        panic!("{answer:?}")
    };
    assert_eq!(*error.error.code(), ErrorCode::TooFast);
    assert_eq!(
        error.refusal().reason(),
        "The AS refused the grant (too_fast): wait"
    );
}

#[test]
fn an_error_of_ours_gets_the_code_and_status_of_gnap() {
    for (error, code, status) in [
        (Errors::security("x"), "invalid_client", 401),
        (Errors::forbidden("x"), "request_denied", 403),
        (Errors::parse("x"), "server_error", 500),
        (Errors::gnap(ErrorCode::UserDenied, "x"), "user_denied", 403),
    ] {
        let mapped = ErrorCode::from(&error);
        assert_eq!(mapped.to_string(), code);
        let error = Errors::gnap(mapped, "x");
        assert_eq!(error.info().status_code.as_u16(), status, "{code}");
    }
}

/// A code of another implementation is kept as it came.
#[test]
fn an_unknown_code_is_kept() {
    let code: ErrorCode = "something_new".parse().unwrap();
    assert_eq!(code, ErrorCode::Other("something_new".to_string()));
    assert_eq!(code.to_string(), "something_new");
}
