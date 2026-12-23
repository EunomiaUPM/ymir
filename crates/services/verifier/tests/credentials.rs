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

//! Each credential of a presentation: signed by its issuer, of the holder, in its dates and
//! neither revoked nor suspended.

mod support;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::routing::get;
use chrono::{Duration, Utc};
use serde_json::{Value, json};
use support::{Party, document};
use ymir_core::errors::Errors;
use ymir_crypto::jwt::JwtClaims;
use ymir_vc::Rejection;
use ymir_vc::status::{Bitstring, BitstringStatusListEntry, StatusPurpose};
use ymir_vc::vcs::VcPayload;
use ymir_verifier::validations::{Binding, verify_vc};

/// A credential of `holder`, before signing it.
fn note(issuer: &Party, holder: &Party) -> Value {
    document(issuer, "Note", "urn:note", json!({ "id": holder.id() }))
}

/// Why `jwt` is refused when `holder` presents it.
async fn refusal(jwt: &str, holder: &Party) -> Errors {
    match verify_vc(jwt, &holder.did).await {
        Ok(_) => panic!("it should have been refused"),
        Err(e) => e,
    }
}

#[tokio::test]
async fn a_credential_of_its_holder_is_accepted() {
    let (issuer, holder) = (Party::new(), Party::new());
    let jwt = issuer.sign(note(&issuer, &holder));
    let presented = verify_vc(&jwt, &holder.did).await.unwrap();
    assert!(matches!(presented.binding, Binding::Subject));
    assert_eq!(presented.types(), ["VerifiableCredential", "Note"]);
}

#[tokio::test]
async fn a_credential_of_another_is_refused() {
    let (issuer, holder, thief) = (Party::new(), Party::new(), Party::new());
    let jwt = issuer.sign(note(&issuer, &holder));
    let refused = refusal(&jwt, &thief).await;
    assert!(refused.reason().contains("does not match holder"));
}

/// The holder writes that someone else issued it, but signs it itself.
#[tokio::test]
async fn it_has_to_be_signed_by_who_it_says() {
    let (issuer, holder) = (Party::new(), Party::new());
    let jwt = holder.sign(note(&issuer, &holder));
    let refused = refusal(&jwt, &holder).await;
    assert!(matches!(refused, Errors::SecurityError { .. }));
}

#[tokio::test]
async fn the_claims_and_the_credential_have_to_agree() {
    let (issuer, holder) = (Party::new(), Party::new());
    let claims = || {
        let payload: VcPayload = serde_json::from_value(note(&issuer, &holder)).unwrap();
        JwtClaims::new(payload)
    };
    let good = claims()
        .with_iss(issuer.id())
        .with_sub(holder.id())
        .with_jti("urn:note");
    let good = issuer.sign_claims(good);
    assert!(verify_vc(&good, &holder.did).await.is_ok());
    for (member, wrong) in [
        ("iss", claims().with_iss(holder.id())),
        ("sub", claims().with_sub(issuer.id())),
        ("jti", claims().with_jti("urn:other")),
    ] {
        let jwt = issuer.sign_claims(wrong);
        let refused = refusal(&jwt, &holder).await;
        assert!(refused.reason().contains(member), "{}", refused.reason());
    }
}

#[tokio::test]
async fn it_is_refused_outside_its_dates() {
    let (issuer, holder) = (Party::new(), Party::new());
    let (past, future) = (
        Utc::now() - Duration::days(1),
        Utc::now() + Duration::days(1),
    );
    for (member, date, rejection) in [
        ("validUntil", past, Rejection::Expired),
        ("validFrom", future, Rejection::NotYetValid),
    ] {
        let mut credential = note(&issuer, &holder);
        credential[member] = json!(date);
        let refused = refusal(&issuer.sign(credential), &holder).await;
        assert_eq!(Rejection::of(&refused), Some(rejection), "{member}");
    }

    let claims = || {
        let payload: VcPayload = serde_json::from_value(note(&issuer, &holder)).unwrap();
        JwtClaims::new(payload)
    };
    for (claims, rejection) in [
        (claims().with_exp(past), Rejection::Expired),
        (claims().with_nbf(future), Rejection::NotYetValid),
    ] {
        let refused = refusal(&issuer.sign_claims(claims), &holder).await;
        assert_eq!(Rejection::of(&refused), Some(rejection));
    }
}

// ===== STATUS ====================================================================================

/// Serves the status list in it; returns its URL.
async fn serve(list: Arc<Mutex<String>>) -> String {
    async fn answer(State(list): State<Arc<Mutex<String>>>) -> String {
        list.lock().unwrap().clone()
    }
    let router = Router::new().route("/list", get(answer)).with_state(list);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/list", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    url
}

/// The list of `purpose` at `url`, of `issuer`, with place 7 marked.
fn status_list(issuer: &Party, purpose: StatusPurpose, url: &str) -> Value {
    let mut places = Bitstring::new(0);
    places.set(7, true).unwrap();
    let subject = json!({
        "id": format!("{url}#list"),
        "type": "BitstringStatusList",
        "statusPurpose": purpose,
        "encodedList": places.encode().unwrap(),
    });
    document(issuer, "BitstringStatusListCredential", url, subject)
}

/// A credential with the place `place` of the list at `url`.
fn with_status(
    issuer: &Party,
    holder: &Party,
    purpose: StatusPurpose,
    url: &str,
    place: u64,
) -> String {
    let mut credential = note(issuer, holder);
    credential["credentialStatus"] = json!(BitstringStatusListEntry::new(url, purpose, place));
    issuer.sign(credential)
}

#[tokio::test]
async fn it_is_refused_when_marked_in_its_list() {
    let (issuer, holder) = (Party::new(), Party::new());
    for (purpose, rejection) in [
        (StatusPurpose::Revocation, Rejection::Revoked),
        (StatusPurpose::Suspension, Rejection::Suspended),
    ] {
        let list = Arc::new(Mutex::new(String::new()));
        let url = serve(list.clone()).await;
        *list.lock().unwrap() = issuer.sign(status_list(&issuer, purpose, &url));
        let unmarked = with_status(&issuer, &holder, purpose, &url, 6);
        assert!(verify_vc(&unmarked, &holder.did).await.is_ok());
        let marked = with_status(&issuer, &holder, purpose, &url, 7);
        let refused = refusal(&marked, &holder).await;
        assert_eq!(Rejection::of(&refused), Some(rejection));
    }
}

/// Whoever serves the list could hide a revocation.
#[tokio::test]
async fn a_list_that_is_not_of_the_issuer_is_not_believed() {
    let (issuer, holder) = (Party::new(), Party::new());
    let list = Arc::new(Mutex::new(String::new()));
    let url = serve(list.clone()).await;
    let jwt = with_status(&issuer, &holder, StatusPurpose::Revocation, &url, 6);
    let stranger = Party::new();
    let good = status_list(&issuer, StatusPurpose::Revocation, &url);
    for wrong in [
        stranger.sign(status_list(&stranger, StatusPurpose::Revocation, &url)),
        // It says that it is of the issuer, but signs it another.
        stranger.sign(good),
        issuer.sign(status_list(&issuer, StatusPurpose::Suspension, &url)),
        "not a list".to_string(),
    ] {
        *list.lock().unwrap() = wrong;
        let refused = refusal(&jwt, &holder).await;
        assert_eq!(Rejection::of(&refused), None);
    }
}
