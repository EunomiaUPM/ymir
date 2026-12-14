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

use axum::Router;
use ymir_http::routes::mount;

use crate::agent_module_trait::AgentModuleTrait;
use crate::module_group::ModuleGroup;
use crate::seeders::BootSeeder;
use crate::workers::BackgroundWorker;
#[cfg(feature = "sea-orm")]
use sea_orm_migration::MigrationTrait;
#[cfg(feature = "grpc")]
use tonic::service::{Routes, RoutesBuilder};

/// The whole agent: the modules an agent's `compose` returns, read by the boot as one router,
/// one set of gRPC routes, its workers and its seeders.
pub struct AgentComposer {
    root: ModuleGroup,
}

impl AgentComposer {
    pub fn new() -> Self {
        Self {
            root: ModuleGroup::new("root"),
        }
    }

    /// Add a module — or a whole [`ModuleGroup`]. Chainable; composition
    /// order = registration order.
    pub fn register(mut self, module: impl AgentModuleTrait + 'static) -> Self {
        self.root = self.root.register(module);
        self
    }

    /// All modules' migrations, concatenated in registration order.
    #[cfg(feature = "sea-orm")]
    pub fn migrations(&self) -> Vec<Box<dyn MigrationTrait>> {
        self.root.migrations()
    }

    /// One axum router with every module's HTTP surface mounted.
    pub fn http_router(&self) -> Router {
        match self.root.http() {
            Some((path, router)) => mount(Router::new(), &path, router),
            None => Router::new(),
        }
    }

    /// One tonic [`Routes`] with every module's gRPC services registered.
    #[cfg(feature = "grpc")]
    pub fn grpc_routes(&self) -> Routes {
        let mut builder = RoutesBuilder::default();
        self.root.grpc(&mut builder);
        builder.routes()
    }

    /// Every module's encoded file descriptor set, for the reflection service.
    #[cfg(feature = "grpc")]
    pub fn grpc_descriptors(&self) -> Vec<&'static [u8]> {
        self.root.grpc_descriptors()
    }

    /// Every module's background workers, in registration order.
    pub fn workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        self.root.workers()
    }

    /// Every module's boot seeders, in registration order.
    pub fn seeders(&self) -> Vec<Box<dyn BootSeeder>> {
        self.root.seeders()
    }
}

impl Default for AgentComposer {
    fn default() -> Self {
        Self::new()
    }
}
