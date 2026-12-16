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


//! Loads an agent's config in three layers (its defaults, then the YAML file, then the environment)
//! and logs it; [`ConfigError`] (5300) when a variable matches no key.

mod config_loader;
mod errors;
mod layers;
mod show_table;

pub use config_loader::ConfigLoader;
pub use errors::{ConfigError, ConfigErrors};
pub use show_table::show_table;
