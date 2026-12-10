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
use serde_json::{Map, Value, json};
use tower::ServiceExt;
use ymir_config::live::Live;
use ymir_core::errors::RepoIntoErrors;
use ymir_core::types::oauth::{RolePath, SYSTEM_USER_ID, UserInfo};
use ymir_keystore::EUNOMIA_KEYSTORE_CONTEXT_URL;
use ymir_keystore::data::repo::parameters::{MockParameterRepoTrait, ParameterRepoErrors};
use ymir_keystore::data::repo::secrets::MockSecretRepoTrait;
use ymir_keystore::entities::entry::Entry;
use ymir_keystore::entities::version::Version;
use ymir_keystore::http::KeystoreRouter;
use ymir_keystore::http::parameters::ParameterRouter;
use ymir_keystore::live::{LiveConfig, LiveConfigEdit};
use ymir_keystore::services::parameters::service::ParameterStoreImpl;
use ymir_keystore::services::secrets::service::SecretStoreImpl;
use ymir_oauth::token_validator::{FixedUserValidator, OauthTokenValidatorTrait};

use crate::support::fixtures::metadata;
use crate::support::scopes::TestUsers;

fn app(repo: MockParameterRepoTrait) -> Router {
    let validator: Arc<dyn OauthTokenValidatorTrait> =
        Arc::new(FixedUserValidator::new(UserInfo::system()));
    ParameterRouter::new(Arc::new(ParameterStoreImpl::new(Arc::new(repo))))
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

/// Optimistic concurrency `VersionConflict` on parameter update translates to HTTP 409 Conflict.
#[tokio::test]
async fn version_conflict_on_update_returns_409_conflict() {
    let mut repo = MockParameterRepoTrait::new();
    repo.expect_put_parameter().returning(|_, _, cmd| {
        Err(ParameterRepoErrors::VersionConflict {
            expected: cmd.expected_version,
            actual: Version::new(5),
        }
        .into_errors())
    });

    let put_body = json!({
        "@context": EUNOMIA_KEYSTORE_CONTEXT_URL,
        "@type": "Parameter",
        "value": {"seconds": 60},
        "expectedVersion": 2
    });
    let req = Request::put("/config/timeout")
        .header("content-type", "application/json")
        .header("authorization", "Bearer any")
        .body(Body::from(put_body.to_string()))
        .unwrap();
    let resp = app(repo).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

/// `LiveConfig::edit` returns HTTP 409 Conflict when `expected_version` is stale.
#[tokio::test]
async fn live_config_stale_expected_version_returns_409_conflict() {
    let live_val = Live::leak(json!({"feature": false}));

    let mut repo = MockParameterRepoTrait::new();
    repo.expect_get_batch_parameters()
        .returning(|tenant, keys| {
            let mut meta = metadata(tenant, keys[0].clone());
            meta.version = Version::new(3);
            Ok(vec![Entry {
                metadata: meta,
                value: json!({"feature": true}),
            }])
        });

    let store = Arc::new(ParameterStoreImpl::new(Arc::new(repo)));
    let live_cfg = LiveConfig::new(live_val, store, |_| Ok(()));
    let err = live_cfg
        .edit(
            &TestUsers::user("root-1", "/admin"),
            LiveConfigEdit {
                value: json!({"feature": true}),
                expected_version: Some(1),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(err.info().status_code, StatusCode::CONFLICT);
}

/// Non-root users cannot mutate `/system/*` keys or spoof `id == "system"` on per-user routes.
#[tokio::test]
async fn non_root_cannot_mutate_reserved_system_keys_or_spoof_system_id() {
    let non_root_validator: Arc<dyn OauthTokenValidatorTrait> = Arc::new(FixedUserValidator::new(
        TestUsers::user("alice", "/admin/team-a"),
    ));
    let router = KeystoreRouter::new(
        Arc::new(ParameterStoreImpl::new(Arc::new(
            MockParameterRepoTrait::new(),
        ))),
        Arc::new(SecretStoreImpl::new(Arc::new(MockSecretRepoTrait::new()))),
        non_root_validator,
    )
    .router();

    let mut body = parameter(EUNOMIA_KEYSTORE_CONTEXT_URL);
    body["key"] = json!("/system/internal-flag");
    let req = Request::post("/parameters")
        .header("content-type", "application/json")
        .header("authorization", "Bearer any")
        .body(Body::from(body.to_string()))
        .unwrap();
    let resp = router.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Spoofed `sub == "system"` without root `/admin` role is rejected by `not_system`.
    let spoofed_system = UserInfo::new(
        SYSTEM_USER_ID,
        None,
        "/admin/team-a".parse::<RolePath>().unwrap(),
        Map::new(),
    );
    let spoof_router = KeystoreRouter::new(
        Arc::new(ParameterStoreImpl::new(Arc::new(
            MockParameterRepoTrait::new(),
        ))),
        Arc::new(SecretStoreImpl::new(Arc::new(MockSecretRepoTrait::new()))),
        Arc::new(FixedUserValidator::new(spoofed_system)),
    )
    .router();
    let list_req = Request::get("/parameters")
        .header("authorization", "Bearer any")
        .body(Body::empty())
        .unwrap();
    let spoof_resp = spoof_router.oneshot(list_req).await.unwrap();
    assert_eq!(spoof_resp.status(), StatusCode::FORBIDDEN);
}
