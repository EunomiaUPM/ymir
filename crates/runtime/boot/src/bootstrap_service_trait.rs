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

#[cfg(feature = "sea-orm")]
use sea_orm_migration::MigrationTrait;
use serde::Serialize;
use ymir_client::config::HostAliasesConfigTrait;
use ymir_core::errors::Outcome;

use ymir_core::config::address::AddressConfigTrait;
use ymir_core::config::loader::ConfigLoader;
use ymir_module_loader::config::RootConfigTrait;
use ymir_module_loader::{AgentComposer, BootSeeder, RootContext};
use ymir_vault::SeedFile;
use ymir_vault::config::VaultConfigTrait;

use crate::default_seeds;

/// What makes a binary an agent: its config, schema, module graph and boot tasks.
#[async_trait::async_trait]
pub trait BootstrapServiceTrait: Send + Sync + 'static {
    /// The agent's config: defaults, then its YAML file, then the environment.
    type Config: ConfigLoader
        + RootConfigTrait
        + AddressConfigTrait
        + VaultConfigTrait
        + HostAliasesConfigTrait
        + Serialize
        + Clone
        + Send
        + Sync
        + 'static;

    /// Table recording applied migrations.
    #[cfg(feature = "sea-orm")]
    const MIGRATION_TABLE: &'static str = "seaql_migrations";

    /// Every migration the agent owns, in FK order; static because `MigratorTrait` is.
    #[cfg(feature = "sea-orm")]
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![]
    }

    /// Wires every module the process hosts; workers and planes are read from the result.
    async fn compose(config: &Self::Config, root: &RootContext) -> Outcome<AgentComposer>;

    /// Files the setup puts into the vault; by default, what ymir's crates read ([`default_seeds`]).
    fn seeds(config: &Self::Config) -> Vec<SeedFile> {
        default_seeds(config)
    }

    /// Text logged when the process starts.
    fn banner(big_name: &str) -> String {
        format!("Starting {big_name}")
    }

    /// Boot tasks, run in order around worker start-up (see `BootPhase`).
    async fn seeders(
        _config: &Self::Config,
        _root: &RootContext,
    ) -> Outcome<Vec<Box<dyn BootSeeder>>> {
        Ok(vec![])
    }
}
