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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

// Errors, types and capabilities live in ymir-core; reexported here at the same paths.
pub use ymir_core::{capabilities, errors, types};
pub use ymir_core::{impl_seaorm_via_str, impl_serde_via_str};

pub mod config;
pub mod data;
pub mod http;
pub mod modules;
pub mod services;
pub mod utils;
pub mod secret;
pub mod registry;
pub mod json_schema;
pub mod http_tracing;
pub mod telemetry;
pub mod serde_utils;
pub mod id_mac;
pub mod paginated_spec;
pub mod query;
pub mod batch_requests;
pub mod vault_utils;
pub mod boot;
pub mod module_loader;
#[cfg(feature = "redis")]
pub mod cache;
pub mod http_global_404;
pub mod oauth;
#[cfg(feature = "grpc")]
pub mod grpc;
