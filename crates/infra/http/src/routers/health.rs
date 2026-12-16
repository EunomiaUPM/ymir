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

use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use ymir_core::client::http_client;

/// Health probes for load balancers and orchestrators, plus the state of the outbound circuits.
pub struct HealthRouter;

impl Default for HealthRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl HealthRouter {
    const HEALTH: &str = "/health";
    const HEALTHZ: &str = "/healthz";
    const LIVENESS: &str = "/liveness";
    const READINESS: &str = "/readiness";
    const CIRCUITS: &str = "/health/circuits";

    pub fn new() -> Self {
        Self {}
    }

    /// `GET /health`, `/healthz`, `/liveness` and `/readiness` answer `OK`; `GET /health/circuits`
    /// lists the outbound hosts whose circuit breaker is open or probing.
    pub fn router(self) -> Router {
        Router::new()
            .route(Self::HEALTH, get(Self::get_ok))
            .route(Self::HEALTHZ, get(Self::get_ok))
            .route(Self::LIVENESS, get(Self::get_ok))
            .route(Self::READINESS, get(Self::get_ok))
            .route(Self::CIRCUITS, get(Self::get_circuits))
    }

    /// Always 200: a failing peer must not take this instance out of rotation.
    async fn get_circuits() -> Json<Value> {
        let degraded: Vec<Value> = http_client()
            .degraded_hosts()
            .into_iter()
            .map(|(host, state)| json!({ "host": host, "state": state.as_str() }))
            .collect();
        let status = if degraded.is_empty() {
            "ok"
        } else {
            "degraded"
        };
        Json(json!({ "status": status, "circuits": degraded }))
    }

    async fn get_ok() -> impl IntoResponse {
        "OK".into_response()
    }
}
