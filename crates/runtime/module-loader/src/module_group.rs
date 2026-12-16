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
use crate::seeders::BootSeeder;
use crate::workers::BackgroundWorker;
#[cfg(feature = "sea-orm")]
use sea_orm_migration::MigrationTrait;
#[cfg(feature = "grpc")]
use tonic::service::RoutesBuilder;

/// Named collection of modules that is itself a module, so groups nest. An optional `prefix`
/// nests every child's HTTP surface under it.
pub struct ModuleGroup {
    name: &'static str,
    prefix: Option<String>,
    modules: Vec<Box<dyn AgentModuleTrait>>,
}

impl ModuleGroup {
    /// Empty group; `name` shows in logs.
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            prefix: None,
            modules: Vec::new(),
        }
    }

    /// Nest all children's HTTP surfaces under `prefix` (e.g. `/dsp`).
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Add a module — or another group. Chainable.
    pub fn register(mut self, module: impl AgentModuleTrait + 'static) -> Self {
        self.modules.push(Box::new(module));
        self
    }
}

impl AgentModuleTrait for ModuleGroup {
    fn name(&self) -> &'static str {
        self.name
    }

    #[cfg(feature = "sea-orm")]
    fn migrations(&self) -> Vec<Box<dyn MigrationTrait>> {
        self.modules.iter().flat_map(|m| m.migrations()).collect()
    }

    fn http(&self) -> Option<(String, Router)> {
        let mut router = Router::new();
        let mut mounted = false;
        for module in &self.modules {
            if let Some((path, sub)) = module.http() {
                tracing::debug!(
                    group = self.name,
                    module = module.name(),
                    path,
                    "mounting HTTP module"
                );
                router = mount(router, &path, sub);
                mounted = true;
            }
        }
        mounted.then(|| (self.prefix.clone().unwrap_or_default(), router))
    }

    #[cfg(feature = "grpc")]
    fn grpc(&self, routes: &mut RoutesBuilder) {
        for module in &self.modules {
            module.grpc(routes);
        }
    }

    #[cfg(feature = "grpc")]
    fn grpc_descriptors(&self) -> Vec<&'static [u8]> {
        self.modules
            .iter()
            .flat_map(|m| m.grpc_descriptors())
            .collect()
    }

    fn workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        self.modules.iter().flat_map(|m| m.workers()).collect()
    }

    fn seeders(&self) -> Vec<Box<dyn BootSeeder>> {
        self.modules.iter().flat_map(|m| m.seeders()).collect()
    }
}
