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

//! The servers of an agent, as background workers; their sockets are bound before spawning, so a
//! taken port fails the boot.

#[cfg(feature = "grpc")]
mod grpc_server;
mod http_server;

#[cfg(feature = "grpc")]
pub(crate) use grpc_server::GrpcServer;
pub(crate) use http_server::HttpServer;

use tokio::net::TcpListener;
use ymir_core::errors::{Errors, Outcome};

/// Binds `0.0.0.0:<port>`, logging under `service`.
async fn listen(port: String, service: &str) -> Outcome<TcpListener> {
    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr)
        .await
        .map_err(|e| Errors::crazy(format!("Error binding {addr}")).with_source(e))?;
    tracing::info!("{service} service listening on {addr}");
    Ok(listener)
}
