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

//! Command line shared by every agent binary: `start` serves, `setup` provisions the database.

use std::marker::PhantomData;

use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use ymir_core::errors::Outcome;
use ymir_http::telemetry::Telemetry;

use crate::BootstrapServiceTrait;
use crate::bootstrapper;

#[derive(Parser, Debug)]
struct CliArgs {
    #[command(subcommand)]
    command: CliCommand,
}

#[derive(Subcommand, Debug)]
enum CliCommand {
    /// Boot the agent and serve until SIGINT/SIGTERM.
    Start(StartArgs),
    /// Write vault secrets and, with `sea-orm`, apply database migrations.
    Setup(SetupArgs),
}

#[derive(Args, Debug)]
pub(crate) struct EnvArgs {
    /// YAML config file; without it, the defaults and the environment.
    #[arg(short, long)]
    pub(crate) env_file: Option<String>,
}

#[derive(Args, Debug)]
pub(crate) struct StartArgs {
    #[command(flatten)]
    pub(crate) env: EnvArgs,
    /// Save the editable config sections of the config file over those saved (changes made at
    /// runtime are lost); without it, the saved ones win.
    #[arg(long)]
    pub(crate) overwrite_config: bool,
}

#[derive(Args, Debug)]
pub(crate) struct SetupArgs {
    #[command(flatten)]
    pub(crate) env: EnvArgs,
    /// Roll back every applied migration before migrating (destroys data).
    #[cfg(feature = "sea-orm")]
    #[arg(long)]
    pub(crate) reset: bool,
    /// Write every vault secret again from its file, over what is there (changes made at runtime,
    /// such as a replaced certificate, are lost).
    #[arg(long)]
    pub(crate) overwrite_secrets: bool,
}

/// Command line of the agent described by `S`.
pub struct AgentCli<S>(PhantomData<S>);

impl<S: BootstrapServiceTrait> AgentCli<S> {
    /// Whole body of an agent's `main`: telemetry, banner, then the requested subcommand.
    /// `version` is the agent's: `env!("CARGO_PKG_VERSION")` in its own crate.
    pub async fn run(
        service_name: &'static str,
        big_name: &'static str,
        version: &'static str,
    ) -> Outcome<()> {
        let telemetry = Telemetry::init(service_name, version);
        tracing::info!("{}", S::banner(big_name));
        let matches = CliArgs::command()
            .name(big_name)
            .version(version)
            .get_matches();
        let args = CliArgs::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
        let outcome = match args.command {
            CliCommand::Start(start) => bootstrapper::start::<S>(&start).await,
            CliCommand::Setup(setup) => bootstrapper::setup::<S>(&setup).await,
        };
        telemetry.shutdown();
        outcome
    }
}
