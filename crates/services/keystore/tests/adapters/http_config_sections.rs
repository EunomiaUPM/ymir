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

//! Config sections router: root only, validates each section, puts a valid one in use, refuses a
//! stale `expectedVersion` with 409, and at boot the saved value wins over the config file.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Request, StatusCode};
use axum::middleware::from_fn_with_state;
use axum::response::Response;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tower::ServiceExt;
use ymir_core::config::editable::EditableTrait;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::Live;
use ymir_keystore::http::ConfigSectionsRouter;
use ymir_keystore::{ConfigSections, ParameterStoreTrait, SectionView};
use ymir_oauth::OauthHttpMiddleware;
use ymir_oauth::token_validator::OauthTokenValidatorTrait;

use crate::support::memory_params::MemoryParameterStore;
use crate::support::role_by_token::RoleByToken;

/// A section like the ones agents edit at runtime: a name that must not be blank and a number.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct AgentSection {
    class_id: String,
    proxy_max_retries: u32,
}

impl EditableTrait for AgentSection {
    fn validate(&self) -> Outcome<()> {
        if self.class_id.trim().is_empty() {
            return Err(Errors::validation("class_id must not be blank"));
        }
        Ok(())
    }
}

fn section(class_id: &str, retries: u32) -> AgentSection {
    AgentSection {
        class_id: class_id.to_string(),
        proxy_max_retries: retries,
    }
}

async fn send(router: &Router, method: &str, token: &str, body: Option<Value>) -> Response {
    let request = Request::builder()
        .method(method)
        .uri("/agent")
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let request = match body {
        Some(body) => request
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    };
    router.clone().oneshot(request.unwrap()).await.unwrap()
}

async fn view(response: Response) -> SectionView {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn config_sections_router_validates_hot_swaps_enforces_409_and_recovers_at_boot() {
    let live = Live::new(section("eunomia-agent", 2));
    let params: Arc<dyn ParameterStoreTrait> = Arc::new(MemoryParameterStore::default());
    let sections = ConfigSections::new(params.clone()).with("agent", live.clone());
    let validator: Arc<dyn OauthTokenValidatorTrait> = Arc::new(RoleByToken);
    let router = ConfigSectionsRouter::new(sections)
        .router()
        .route_layer(from_fn_with_state(validator, OauthHttpMiddleware::run));

    // Non-root user is denied with 403 Forbidden.
    let non_root = send(&router, "GET", "user-tok", None).await;
    assert_eq!(non_root.status(), StatusCode::FORBIDDEN);

    // Initial GET returns file value with `version: None`.
    let get_init = send(&router, "GET", "root-tok", None).await;
    assert_eq!(get_init.status(), StatusCode::OK);
    let init_view = view(get_init).await;
    assert_eq!(init_view.version, None);
    assert_eq!(init_view.value["proxy_max_retries"], 2);

    // Invalid payload (blank `class_id`) is rejected with 400 Bad Request before persisting.
    let bad_edit = json!({ "value": section("   ", 5), "expectedVersion": null });
    let bad_res = send(&router, "PUT", "root-tok", Some(bad_edit)).await;
    assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);

    // First valid PUT (`expectedVersion: None`) saves version 1 and puts the value in use.
    let edit_v1 = json!({ "value": section("eunomia-prod", 5), "expectedVersion": null });
    let put_v1 = send(&router, "PUT", "root-tok", Some(edit_v1.clone())).await;
    assert_eq!(put_v1.status(), StatusCode::OK);
    assert_eq!(view(put_v1).await.version, Some(1));
    assert_eq!(live.get().proxy_max_retries, 5);
    assert_eq!(live.get().class_id, "eunomia-prod");

    // Stale PUT (`expectedVersion: None` when version 1 is saved) returns `409 Conflict`.
    let stale_res = send(&router, "PUT", "root-tok", Some(edit_v1)).await;
    assert_eq!(stale_res.status(), StatusCode::CONFLICT);

    // At boot (`load_saved`) the saved section wins over the config file's value.
    let restarted = Live::new(section("eunomia-agent", 2));
    ConfigSections::new(params)
        .with("agent", restarted.clone())
        .load_saved(false)
        .await
        .unwrap();
    assert_eq!(restarted.get().class_id, "eunomia-prod");
    assert_eq!(restarted.get().proxy_max_retries, 5);
}
