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

//! How an agent is put together from modules: each [`AgentModuleTrait`] brings its HTTP and gRPC
//! surfaces, workers and seeders, [`AgentComposer`] joins them for the boot, and [`RootContext`]
//! holds what all of them share.

mod agent_composer;
mod agent_module_trait;
pub mod config;
mod module_group;
mod root_context;
mod seeders;
mod workers;

pub use agent_composer::AgentComposer;
pub use agent_module_trait::AgentModuleTrait;
pub use module_group::ModuleGroup;
pub use root_context::RootContext;
#[cfg(feature = "redis")]
pub use seeders::RedisCacheFlush;
pub use seeders::{BootPhase, BootSeeder};
pub use workers::{BackgroundWorker, WorkerExit, WorkerSet};
