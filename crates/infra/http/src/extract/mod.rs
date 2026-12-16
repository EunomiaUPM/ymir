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

//! What handlers pull out of a request: [`Extract`] for bodies, query parameters, tokens and path
//! URNs, and the axum extractors [`PathId`] and [`ExtractedHeaders`].

mod auth;
mod body;
mod path;
mod trace_headers;

pub use path::PathId;
pub use trace_headers::ExtractedHeaders;

/// Pulls typed values out of a request, mapping failures to `Errors`.
pub struct Extract;
