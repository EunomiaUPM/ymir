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

//! The routers the boot mounts on every server: health probes, the OpenAPI document and the 404
//! fallback, and the security headers it puts on every response.

mod health;
mod not_found;
mod openapi;
mod security;

pub use health::HealthRouter;
pub use not_found::not_found;
pub use openapi::OpenapiRouter;
pub use security::with_security_headers;
