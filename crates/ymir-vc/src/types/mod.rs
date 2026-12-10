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

//! What kind of credential: its type, format, configuration id, data model version, and the
//! types our data space defines.

mod data_model;
pub mod dataspace;
mod format;
mod requirement;
mod type_config;
mod vc_type;

pub use data_model::W3cDataModelVersion;
pub use format::VcFormat;
pub use requirement::VcRequirement;
pub use type_config::VcTypeConfig;
pub use vc_type::VcType;
