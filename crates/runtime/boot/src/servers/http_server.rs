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

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum_server::Handle;
use axum_server::accept::NoDelayAcceptor;
use axum_server::tls_rustls::RustlsConfig;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use ymir_core::errors::{Errors, Outcome};
use ymir_module_loader::BackgroundWorker;
use ymir_vault::VaultTrait;

use crate::secrets::{TLS_CERT, TLS_KEY};

/// Time in-flight requests get to finish once shutdown starts.
const DRAIN: Duration = Duration::from_secs(10);

/// Axum server, plain or with TLS.
pub(crate) struct HttpServer {
    listener: TcpListener,
    router: Router,
    tls: Option<RustlsConfig>,
}

impl HttpServer {
    pub(crate) async fn bind(
        port: String,
        router: Router,
        tls: Option<RustlsConfig>,
    ) -> Outcome<Self> {
        let listener = super::listen(port, "HTTP").await?;
        Ok(Self {
            listener,
            router,
            tls,
        })
    }

    /// Address actually bound, useful when the port was `0`.
    #[cfg(test)]
    pub(crate) fn local_addr(&self) -> Outcome<SocketAddr> {
        self.listener
            .local_addr()
            .map_err(|e| Errors::crazy("HTTP listener has no local address").with_source(e))
    }

    /// The domain certificate (with its chain) and its key, from the vault.
    pub(crate) async fn tls_from_vault(vault: &dyn VaultTrait) -> Outcome<RustlsConfig> {
        let cert = vault.read(&TLS_CERT).await?;
        let key = vault.read(&TLS_KEY).await?;
        let _ = rustls::crypto::ring::default_provider().install_default();
        RustlsConfig::from_pem(
            cert.text().as_bytes().to_vec(),
            key.text().as_bytes().to_vec(),
        )
        .await
        .map_err(|e| Errors::crazy("Error parsing TLS certificate").with_source(e))
    }

    /// A handle that drains the server, for at most [`DRAIN`], once `token` is cancelled.
    fn drain_on(token: CancellationToken) -> Handle<SocketAddr> {
        let handle = Handle::new();
        let drain = handle.clone();
        tokio::spawn(async move {
            token.cancelled().await;
            drain.graceful_shutdown(Some(DRAIN));
        });
        handle
    }
}

#[async_trait::async_trait]
impl BackgroundWorker for HttpServer {
    fn name(&self) -> &'static str {
        if self.tls.is_some() { "https" } else { "http" }
    }

    async fn run(self: Box<Self>, token: CancellationToken) -> Outcome<()> {
        let handle = Self::drain_on(token);
        let listener = self
            .listener
            .into_std()
            .map_err(|e| Errors::crazy("Error detaching the HTTP listener").with_source(e))?;
        let app = self.router.into_make_service();
        let served = match self.tls {
            Some(tls) => {
                axum_server::from_tcp_rustls(listener, tls)
                    .map_err(|e| Errors::crazy("Error creating the HTTPS server").with_source(e))?
                    .handle(handle)
                    .serve(app)
                    .await
            }
            None => {
                axum_server::from_tcp(listener)
                    .map_err(|e| Errors::crazy("Error creating the HTTP server").with_source(e))?
                    .acceptor(NoDelayAcceptor)
                    .handle(handle)
                    .serve(app)
                    .await
            }
        };
        served.map_err(|e| Errors::crazy("HTTP server stopped").with_source(e))
    }
}
