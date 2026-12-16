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

//! Parameter router: bodies travel as JSON-LD in the keystore context; a mocked repository.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;
use ymir_core::errors::Errors;
use ymir_core::types::access::UserInfo;
use ymir_keystore::data::repo::traits::MockParameterRepoTrait;
use ymir_keystore::entities::{Entry, Version};
use ymir_keystore::http::ParameterRouter;
use ymir_keystore::services::parameters::ParameterStore;
use ymir_keystore::{EUNOMIA_KEYSTORE_CONTEXT_URL, EntryKind, KeystoreErrors};
use ymir_oauth::token_validator::{FixedUserValidator, OauthTokenValidatorTrait};

use crate::support::fixtures::metadata;

fn app(repo: MockParameterRepoTrait) -> Router {
    let validator: Arc<dyn OauthTokenValidatorTrait> =
        Arc::new(FixedUserValidator::new(UserInfo::system()));
    ParameterRouter::new(Arc::new(ParameterStore::new(Arc::new(repo))))
        .router()
        .route_layer(axum::middleware::from_fn_with_state(
            validator,
            ymir_oauth::OauthHttpMiddleware::run,
        ))
}

async fn post(app: Router, body: Value) -> (StatusCode, Value) {
    let request = Request::post("/")
        .header("content-type", "application/json")
        .header("authorization", "Bearer any")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn parameter(context: &str) -> Value {
    json!({
        "@context": context,
        "@type": "Parameter",
        "key": "/config/timeout",
        "value": {"seconds": 30},
        "description": "Request timeout"
    })
}

/// A parameter in the keystore context is created and answered with its context and type.
#[tokio::test]
async fn parameter_is_answered_as_json_ld() {
    let mut repo = MockParameterRepoTrait::new();
    repo.expect_create_parameter().returning(|tenant, cmd| {
        Ok(Entry {
            metadata: metadata(tenant, cmd.key.clone()),
            value: cmd.value.clone(),
        })
    });
    let (status, answer) = post(app(repo), parameter(EUNOMIA_KEYSTORE_CONTEXT_URL)).await;
    assert_eq!(status, StatusCode::CREATED, "{answer}");
    assert_eq!(answer["@context"], EUNOMIA_KEYSTORE_CONTEXT_URL);
    assert_eq!(answer["@type"], "Parameter");
    assert_eq!(answer["value"]["seconds"], 30);
}

/// A parameter of another type is refused before the repository is touched.
#[tokio::test]
async fn parameter_of_another_type_is_refused() {
    let mut body = parameter(EUNOMIA_KEYSTORE_CONTEXT_URL);
    body["@type"] = json!("Secret");
    let (status, _) = post(app(MockParameterRepoTrait::new()), body).await;
    assert!(status.is_client_error(), "{status}");
}

/// Creating a key twice answers 409 the second time.
#[tokio::test]
async fn creating_a_taken_key_answers_409() {
    let mut repo = MockParameterRepoTrait::new();
    let mut taken = false;
    repo.expect_create_parameter()
        .times(2)
        .returning(move |tenant, cmd| {
            if std::mem::replace(&mut taken, true) {
                return Err(Errors::entry_already_exists(EntryKind::Parameter, &cmd.key));
            }
            Ok(Entry {
                metadata: metadata(tenant, cmd.key.clone()),
                value: cmd.value.clone(),
            })
        });
    let app = app(repo);
    let (first, _) = post(app.clone(), parameter(EUNOMIA_KEYSTORE_CONTEXT_URL)).await;
    let (second, answer) = post(app, parameter(EUNOMIA_KEYSTORE_CONTEXT_URL)).await;
    assert_eq!(first, StatusCode::CREATED);
    assert_eq!(second, StatusCode::CONFLICT, "{answer}");
}

/// An update over a stale version answers 409.
#[tokio::test]
async fn stale_version_on_update_answers_409() {
    let mut repo = MockParameterRepoTrait::new();
    repo.expect_put_parameter().returning(|_, key, cmd, _| {
        Err(Errors::entry_version_conflict(
            EntryKind::Parameter,
            key,
            cmd.expected_version,
            Version::new(5),
        ))
    });
    let body = json!({
        "@context": EUNOMIA_KEYSTORE_CONTEXT_URL,
        "@type": "Parameter",
        "value": {"seconds": 60},
        "expectedVersion": 2
    });
    let request = Request::put("/config/timeout")
        .header("content-type", "application/json")
        .header("authorization", "Bearer any")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app(repo).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CONFLICT);
}
