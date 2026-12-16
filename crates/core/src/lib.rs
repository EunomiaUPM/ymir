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

//! Base of every ymir crate: errors, id and serde macros, small utils, shared types (access,
//! participants, secrets, JSON-LD, `Live`), the shared config (hosts, API) and the HTTP client.

pub mod config;
#[cfg(feature = "entities")]
pub mod entities;
pub mod errors;
mod macros;
pub mod registry;
pub mod types;
pub mod utils;

#[cfg(feature = "client")]
pub mod client;
