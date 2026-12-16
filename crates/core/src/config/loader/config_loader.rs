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

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::errors::Outcome;

use super::layers;

/// An agent's config, in three layers: its defaults, then the YAML file, then the environment.
pub trait ConfigLoader: Default + Serialize + DeserializeOwned {
    /// Prefix of the variables that override it: `EUNOMIA_DS_AGENT__API__VERSION` sets
    /// `api.version`.
    const ENV_PREFIX: &'static str;

    /// Reads the config; override it to validate what [`ConfigLoader::layered`] gives.
    fn load(file: Option<&str>) -> Outcome<Self> {
        Self::layered(file)
    }

    /// Defaults, then `file` if any (relative to the working directory), then the environment.
    fn layered(file: Option<&str>) -> Outcome<Self> {
        let vars = std::env::vars_os().filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        });
        layers::layered(file, Self::ENV_PREFIX, vars)
    }
}
