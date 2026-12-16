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

//! Keystore router: who reaches the per-user routes.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;
use ymir_core::types::access::{SYSTEM_USER_ID, UserInfo};
use ymir_keystore::data::repo::traits::{MockParameterRepoTrait, MockSecretRepoTrait};
use ymir_keystore::entities::Entry;
use ymir_keystore::http::KeystoreRouter;
use ymir_keystore::services::parameters::ParameterStore;
use ymir_keystore::services::secrets::SecretStore;
use ymir_oauth::token_validator::FixedUserValidator;

use crate::support::fixtures::metadata;
use crate::support::scopes::TestUsers;

fn app(user: UserInfo, parameters: MockParameterRepoTrait) -> Router {
    KeystoreRouter::new(
        Arc::new(ParameterStore::new(Arc::new(parameters))),
        Arc::new(SecretStore::new(Arc::new(MockSecretRepoTrait::new()))),
        Arc::new(FixedUserValidator::new(user)),
    )
    .router()
}

async fn get(app: Router, uri: &str) -> StatusCode {
    let request = Request::get(uri)
        .header("authorization", "Bearer any")
        .body(Body::empty())
        .unwrap();
    app.oneshot(request).await.unwrap().status()
}

/// A caller with the `system` id but without the root role is refused on the per-user routes.
#[tokio::test]
async fn system_id_without_root_is_forbidden() {
    let spoofed = TestUsers::user(SYSTEM_USER_ID, "/admin/team-a");
    let status = get(
        app(spoofed, MockParameterRepoTrait::new()),
        "/parameters/config/timeout",
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

/// The dev static user (`system`, root) still reads its own entries on the per-user routes.
#[tokio::test]
async fn system_root_reaches_its_entries() {
    let mut repo = MockParameterRepoTrait::new();
    repo.expect_get_parameter_by_key().returning(|tenant, key| {
        Ok(Some(Entry {
            metadata: metadata(tenant, key.clone()),
            value: json!({"seconds": 30}),
        }))
    });
    let status = get(app(UserInfo::system(), repo), "/parameters/config/timeout").await;
    assert_eq!(status, StatusCode::OK);
}
