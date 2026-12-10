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

//! Start-up sequence of an agent process, from config loading to graceful shutdown.

use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

use tokio_util::sync::CancellationToken;
use ymir_config::traits::{ApiConfigTrait, ConnectionConfigTrait, HostsConfigTrait};
use ymir_config::types::HostType;
use ymir_core::errors::{Errors, Outcome};
use ymir_http::HealthRouter;
use ymir_vault::VaultTrait;
use ymir_vault::global::VaultService;

use crate::BootstrapServiceTrait;
use crate::migrations::SetupMigrator;
#[cfg(feature = "grpc")]
use crate::servers::GrpcServer;
use crate::servers::HttpServer;
use crate::shutdown::ShutdownSignal;
use ymir_config::traits::{CommonConfigTrait, ConfigLoader};
use ymir_config::values::show_table;
use ymir_http::http_global_404::global_handler_404;
use ymir_http::http_tracing::HttpTracing;
use ymir_module_loader::root_context::RootContext;
use ymir_module_loader::seeders::{BootPhase, BootSeeder};
use ymir_module_loader::service_composer::ServiceComposer;
use ymir_module_loader::workers::{WorkerExit, WorkerSet};
use ymir_vault::vault_utils::VaultSelector;

/// Time workers get to drain once shutdown starts.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(15);

/// Runs the `start` and `setup` sequences of the agent described by `S`.
pub struct Bootstrapper<S>(PhantomData<S>);

impl<S: BootstrapServiceTrait> Bootstrapper<S> {
    /// Serves the agent until SIGINT/SIGTERM, or fails when a worker stops on its own.
    pub async fn start(env_file: &str) -> Outcome<()> {
        let (config, vault) = Self::load(env_file)?;
        let root = RootContext::connect(config.common(), vault).await?;
        // Infrastructure seeders (straight to the DB) run before the graph exists; module
        // seeders are built on composed services, so they run right after composing.
        let (before, mut after): (Vec<_>, Vec<_>) = S::seeders(&config, &root)
            .await?
            .into_iter()
            .partition(|s| s.phase() == BootPhase::BeforeServe);
        Self::seed(&before).await?;

        tracing::info!("Composing service graph...");
        let composer = S::compose(&config, &root).await?;
        let (module_before, module_after): (Vec<_>, Vec<_>) = composer
            .seeders()
            .into_iter()
            .partition(|s| s.phase() == BootPhase::BeforeServe);
        Self::seed(&module_before).await?;
        after.extend(module_after);
        let mut workers = WorkerSet::new(CancellationToken::new());
        workers.spawn(Box::new(
            Self::http_server(&config, &root.vault, &composer).await?,
        ));
        #[cfg(feature = "grpc")]
        if let Some(grpc) = Self::grpc_server(&config, &composer).await? {
            workers.spawn(Box::new(grpc));
        }
        workers.spawn_all(composer.workers());

        if let Err(e) = Self::seed(&after).await {
            workers.shutdown(SHUTDOWN_GRACE).await;
            return Err(e);
        }

        tracing::info!("System is RUNNING. Waiting for termination signal...");
        let outcome = tokio::select! {
            _ = ShutdownSignal::received() => {
                tracing::info!("Termination signal received");
                Ok(())
            }
            exit = workers.wait_any() => Self::unexpected(exit),
        };
        tracing::info!("Initiating graceful shutdown...");
        workers.shutdown(SHUTDOWN_GRACE).await;
        tracing::info!("Terminating process.");
        outcome
    }

    /// Writes the vault secrets that are missing (all of them with `overwrite_secrets`) and
    /// applies the agent's migrations.
    pub async fn setup(env_file: &str, reset: bool, overwrite_secrets: bool) -> Outcome<()> {
        let (config, vault) = Self::load(env_file)?;
        // vault.write_all_secrets(None).await?;
        if overwrite_secrets {
            vault.write_all_secrets(None).await?;
        } else {
            vault.write_missing_secrets(None).await?;
        }
        if S::migrations().is_empty() {
            tracing::info!("Agent owns no migrations, nothing to migrate");
            return Ok(());
        }
        let db = vault.get_db_connection(config.common()).await?;
        SetupMigrator::<S>::run(&db, reset).await
    }

    fn load(env_file: &str) -> Outcome<(S::Config, Arc<VaultService>)> {
        let config = S::Config::load(env_file)?;
        show_table(&config)?;
        let vault = Arc::new(VaultSelector::select(config.common())?);
        Ok((config, vault))
    }

    async fn seed(seeders: &[Box<dyn BootSeeder>]) -> Outcome<()> {
        for seeder in seeders {
            tracing::info!(seeder = seeder.name(), "Running boot seeder");
            seeder.seed().await?;
        }
        Ok(())
    }

    /// Composed HTTP plane plus the process-wide health and 404 surfaces.
    async fn http_server(
        config: &S::Config,
        vault: &VaultService,
        composer: &ServiceComposer,
    ) -> Outcome<HttpServer> {
        let common = config.common();
        let router = composer
            .http_router()
            .merge(HealthRouter::new().router())
            .nest(&common.get_api_version(), HealthRouter::new().router())
            .fallback(global_handler_404)
            .layer(axum::middleware::from_fn(HttpTracing::record_http_duration))
            .layer(HttpTracing::http_layer());
        let tls = match common.is_prod() && !common.has_proxy() {
            true => Some(HttpServer::tls_from_vault(vault).await?),
            false => None,
        };
        HttpServer::bind(common.get_internal_port(HostType::Http), router, tls).await
    }

    /// `None` when no gRPC host is configured or no module has a gRPC plane.
    #[cfg(feature = "grpc")]
    async fn grpc_server(
        config: &S::Config,
        composer: &ServiceComposer,
    ) -> Outcome<Option<GrpcServer>> {
        let common = config.common();
        let descriptors = composer.grpc_descriptors();
        if common.grpc().is_none() || descriptors.is_empty() {
            tracing::info!("No gRPC host or gRPC services, skipping gRPC server");
            return Ok(None);
        }
        let port = common.get_internal_port(HostType::Grpc);
        Ok(Some(
            GrpcServer::bind(port, composer.grpc_routes(), descriptors).await?,
        ))
    }

    fn unexpected(exit: WorkerExit) -> Outcome<()> {
        let reason = match exit.result {
            Ok(()) => "stopped".to_string(),
            Err(e) => format!("failed: {e}"),
        };
        tracing::error!(worker = exit.name, "Worker {reason} unexpectedly");
        Err(Errors::crazy(
            format!("Worker '{}' {reason} unexpectedly", exit.name),
            None,
        ))
    }
}
