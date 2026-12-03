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

//! Base of every ymir crate: errors, id and serde macros, small utils, participants, secrets,
//! OAuth user types and the shared HTTP client.

pub mod errors;
pub mod id_mac;
mod macros;
pub mod registry;
pub mod secret;
pub mod serde_utils;
pub mod types;
pub mod utils;

#[cfg(feature = "client")]
pub mod client;
