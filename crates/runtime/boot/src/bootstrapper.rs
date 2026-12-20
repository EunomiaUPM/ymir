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

use std::time::Duration;

use tokio_util::sync::CancellationToken;
use ymir_client::config::HostAliasesConfigTrait;
use ymir_core::config::address::{AddressConfigTrait, HostSetConfigTrait, Transport};
use ymir_core::config::loader::{ConfigLoader, show_table};
use ymir_core::errors::{Errors, Outcome};
use ymir_http::routers::{HealthRouter, not_found, with_security_headers};
use ymir_http::telemetry::HttpTracing;
use ymir_module_loader::config::ConnectionConfigTrait;
use ymir_module_loader::{AgentComposer, RootContext, WorkerExit, WorkerSet};
use ymir_vault::VaultTrait;
use ymir_vault::config::VaultConfigTrait;

use crate::BootstrapServiceTrait;
use crate::cli::{SetupArgs, StartArgs};
#[cfg(feature = "sea-orm")]
use crate::migrations::SetupMigrator;
use crate::seeders::Seeders;
#[cfg(feature = "grpc")]
use crate::servers::GrpcServer;
use crate::servers::HttpServer;
use crate::shutdown::ShutdownSignal;

/// Time workers get to drain once shutdown starts.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(15);

/// Serves the agent `S` until SIGINT/SIGTERM, or fails when a worker stops on its own.
pub(crate) async fn start<S: BootstrapServiceTrait>(args: &StartArgs) -> Outcome<()> {
    let config = load::<S>(args.env.env_file.as_deref())?;
    config.apply_host_aliases()?;
    let vault = config.open_vault(config.is_prod())?;
    let mut root = RootContext::connect(&config, vault).await?;
    root.overwrite_config = args.overwrite_config;

    // The agent's seeders go straight to the database, before the modules exist; the modules'
    // are built on their services, so they come once composed.
    let mut seeders = Seeders::new(S::seeders(&config, &root).await?);
    seeders.run_before_serve().await?;
    tracing::info!("Composing service graph...");
    let composer = S::compose(&config, &root).await?;
    seeders.add(composer.seeders());
    seeders.run_before_serve().await?;

    let workers = spawn::<S>(&config, &root, &composer).await?;
    if let Err(e) = seeders.run_after_serve().await {
        workers.shutdown(SHUTDOWN_GRACE).await;
        return Err(e);
    }
    serve(workers).await
}

/// Seeds the vault and, with `sea-orm`, applies the migrations of the agent `S`.
pub(crate) async fn setup<S: BootstrapServiceTrait>(args: &SetupArgs) -> Outcome<()> {
    let config = load::<S>(args.env.env_file.as_deref())?;
    let vault = config.open_vault(config.is_prod())?;
    seed_vault::<S>(&config, &*vault, args.overwrite_secrets).await?;
    #[cfg(feature = "sea-orm")]
    migrate::<S>(&config, &*vault, args.reset).await?;
    Ok(())
}

/// Seeds the vault from `seed_dir`: every file again with `overwrite`, else only the missing ones.
async fn seed_vault<S: BootstrapServiceTrait>(
    config: &S::Config,
    vault: &dyn VaultTrait,
    overwrite: bool,
) -> Outcome<()> {
    let seeds = S::seeds(config);
    let seed_dir = &config.vault().seed_dir;
    if overwrite {
        vault.seed_all(&seeds, seed_dir).await
    } else {
        vault.seed_missing(&seeds, seed_dir).await
    }
}

/// The agent's migrations; `reset` first rolls back every applied one (destroys data).
#[cfg(feature = "sea-orm")]
async fn migrate<S: BootstrapServiceTrait>(
    config: &S::Config,
    vault: &dyn VaultTrait,
    reset: bool,
) -> Outcome<()> {
    if S::migrations().is_empty() {
        tracing::info!("Agent owns no migrations, nothing to migrate");
        return Ok(());
    }
    let db = RootContext::open_database(config, vault).await?;
    SetupMigrator::<S>::run(&db, reset).await
}

/// The config (without `env_file`, the defaults and the environment), logged.
fn load<S: BootstrapServiceTrait>(env_file: Option<&str>) -> Outcome<S::Config> {
    let config = S::Config::load(env_file)?;
    show_table(&config)?;
    Ok(config)
}

/// The servers and every module's workers, running.
async fn spawn<S: BootstrapServiceTrait>(
    config: &S::Config,
    root: &RootContext,
    composer: &AgentComposer,
) -> Outcome<WorkerSet> {
    let mut workers = WorkerSet::new(CancellationToken::new());
    workers.spawn(Box::new(
        http_server::<S>(config, &*root.vault, composer).await?,
    ));
    #[cfg(feature = "grpc")]
    if let Some(grpc) = grpc_server::<S>(config, composer).await? {
        workers.spawn(Box::new(grpc));
    }
    workers.spawn_all(composer.workers());
    Ok(workers)
}

/// Waits for SIGINT/SIGTERM or a worker that stops on its own, then stops them all.
async fn serve(mut workers: WorkerSet) -> Outcome<()> {
    tracing::info!("System is RUNNING. Waiting for termination signal...");
    let outcome = tokio::select! {
        _ = ShutdownSignal::received() => {
            tracing::info!("Termination signal received");
            Ok(())
        }
        exit = workers.wait_any() => unexpected(exit),
    };
    tracing::info!("Initiating graceful shutdown...");
    workers.shutdown(SHUTDOWN_GRACE).await;
    tracing::info!("Terminating process.");
    outcome
}

/// The composed HTTP plane plus the health check and the 404; TLS from the vault in production
/// without a proxy.
async fn http_server<S: BootstrapServiceTrait>(
    config: &S::Config,
    vault: &dyn VaultTrait,
    composer: &AgentComposer,
) -> Outcome<HttpServer> {
    let router = composer
        .http_router()
        .merge(HealthRouter::new().router())
        .nest(&config.api_path(), HealthRouter::new().router())
        .fallback(not_found);
    let router = HttpTracing::wrap(with_security_headers(router));
    let tls = if config.is_prod() && !config.has_proxy() {
        Some(HttpServer::tls_from_vault(vault).await?)
    } else {
        None
    };
    HttpServer::bind(config.hosts().internal_port(Transport::Http), router, tls).await
}

/// `None` when no gRPC host is configured or no module has a gRPC plane.
#[cfg(feature = "grpc")]
async fn grpc_server<S: BootstrapServiceTrait>(
    config: &S::Config,
    composer: &AgentComposer,
) -> Outcome<Option<GrpcServer>> {
    let descriptors = composer.grpc_descriptors();
    if config.hosts().grpc().is_none() || descriptors.is_empty() {
        tracing::info!("No gRPC host or gRPC services, skipping gRPC server");
        return Ok(None);
    }
    let port = config.hosts().internal_port(Transport::Grpc);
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
    Err(Errors::crazy(format!(
        "Worker '{}' {reason} unexpectedly",
        exit.name
    )))
}
