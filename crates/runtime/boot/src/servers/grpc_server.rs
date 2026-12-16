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

use std::time::Duration;

use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tonic::service::Routes;
use tonic::transport::Server;
use tonic::transport::server::TcpIncoming;
use ymir_core::errors::{Errors, Outcome};
use ymir_http::telemetry::HttpTracing;
use ymir_module_loader::BackgroundWorker;

/// Tonic server hosting the composed gRPC routes plus a v1 reflection service.
pub(crate) struct GrpcServer {
    listener: TcpListener,
    routes: Routes,
    descriptors: Vec<&'static [u8]>,
}

impl GrpcServer {
    /// `descriptors` feed the reflection service.
    pub(crate) async fn bind(
        port: String,
        routes: Routes,
        descriptors: Vec<&'static [u8]>,
    ) -> Outcome<Self> {
        let listener = super::listen(port, "gRPC").await?;
        Ok(Self {
            listener,
            routes,
            descriptors,
        })
    }
}

#[async_trait::async_trait]
impl BackgroundWorker for GrpcServer {
    fn name(&self) -> &'static str {
        "grpc"
    }

    async fn run(self: Box<Self>, token: CancellationToken) -> Outcome<()> {
        let mut reflection = tonic_reflection::server::Builder::configure();
        for descriptor in self.descriptors {
            reflection = reflection.register_encoded_file_descriptor_set(descriptor);
        }
        let reflection = reflection
            .build_v1()
            .map_err(|e| Errors::crazy("Error building gRPC reflection").with_source(e))?;
        let incoming = TcpIncoming::from(self.listener)
            .with_nodelay(Some(true))
            .with_keepalive(Some(Duration::from_secs(60)));
        Server::builder()
            .layer(HttpTracing::grpc_layer())
            .add_routes(self.routes)
            .add_service(reflection)
            .serve_with_incoming_shutdown(incoming, token.cancelled_owned())
            .await
            .map_err(|e| Errors::crazy("gRPC server crashed").with_source(e))
    }
}
