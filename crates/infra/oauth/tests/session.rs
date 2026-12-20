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

//! `SessionRouter` behind the middleware, and without it.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use axum::middleware::from_fn_with_state;
use serde_json::{Value, json};
use tower::ServiceExt;
use ymir_core::types::access::UserInfo;
use ymir_oauth::token_validator::{FixedUserValidator, OauthTokenValidatorTrait};
use ymir_oauth::{OauthHttpMiddleware, SessionRouter, SessionRoutes};

fn ask_me() -> Request<Body> {
    Request::get(SessionRoutes::ME).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn me_is_the_user_of_the_middleware() {
    let claims = json!({"preferred_username": "ana"})
        .as_object()
        .unwrap()
        .clone();
    let role = "/admin/upm".parse().unwrap();
    let ana = UserInfo::new("ana-id", Some("ana@upm.es".to_string()), role, claims);
    let validator: Arc<dyn OauthTokenValidatorTrait> = Arc::new(FixedUserValidator::new(ana));
    let guard = from_fn_with_state(validator, OauthHttpMiddleware::run);

    let res = SessionRouter::router()
        .route_layer(guard)
        .oneshot(ask_me())
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({
            "userId": "ana-id",
            "username": "ana",
            "email": "ana@upm.es",
            "role": "/admin/upm",
            "root": false,
        })
    );
}

#[tokio::test]
async fn me_without_the_middleware_is_a_401() {
    let res = SessionRouter::router().oneshot(ask_me()).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}
