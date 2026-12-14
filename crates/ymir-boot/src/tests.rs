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

//! HttpServer as a worker.

use std::time::Duration;

use axum::Router;
use axum::routing::get;
use tokio_util::sync::CancellationToken;
use ymir_core::client::{ClientTrait, http_client};
use ymir_module_loader::WorkerSet;

use crate::servers::HttpServer;

/// HttpServer serves requests as a worker and stops cleanly when cancelled.
#[tokio::test]
async fn http_server_serves_until_cancelled() {
    let router = Router::new().route("/ping", get(|| async { "pong" }));
    let server = HttpServer::bind("0".to_string(), router, None)
        .await
        .unwrap();
    let addr = server.local_addr().unwrap();
    let token = CancellationToken::new();
    let mut workers = WorkerSet::new(token.clone());
    workers.spawn(Box::new(server));

    let body = http_client()
        .get(&format!("http://127.0.0.1:{}/ping", addr.port()), None)
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert_eq!(body, "pong");

    token.cancel();
    let exit = tokio::time::timeout(Duration::from_secs(5), workers.wait_any())
        .await
        .expect("server stops once cancelled");
    assert_eq!(exit.name, "http");
    assert!(exit.result.is_ok());
}
