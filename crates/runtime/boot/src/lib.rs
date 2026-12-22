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

//! What every agent binary shares: its `main` is `AgentCli::<Boot>::run(name, big_name, version)`, where
//! `Boot` implements [`BootstrapServiceTrait`] (config, migrations, the modules it composes, vault
//! seeds, boot tasks). `start` serves until SIGINT or SIGTERM; `setup` seeds the vault and, with
//! `sea-orm`, migrates.

mod bootstrap_service_trait;
mod bootstrapper;
mod cli;
#[cfg(feature = "sea-orm")]
mod migrations;
mod secrets;
mod seeders;
mod servers;
mod shutdown;

pub use bootstrap_service_trait::BootstrapServiceTrait;
pub use cli::AgentCli;
#[cfg(feature = "sea-orm")]
pub use migrations::SetupMigrator;
pub use secrets::{TLS_CERT, TLS_KEY, default_seeds};

#[cfg(test)]
mod tests;
