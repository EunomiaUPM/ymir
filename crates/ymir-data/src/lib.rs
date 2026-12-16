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

//! Persistence: entities, migrations, repositories and listings; with `sea-orm`, the `db` config
//! section; with `api`, the list contract (pagination, query specs, batch lookups).

#[cfg(feature = "sea-orm")]
pub mod config;
pub mod entities;
#[cfg(feature = "json-schema")]
pub mod json_schema;
#[cfg(feature = "sea-orm")]
pub mod migrations;
#[cfg(feature = "api")]
pub mod paginated_spec;
#[cfg(feature = "api")]
pub mod query;
pub mod repo;

#[cfg(feature = "api")]
mod batch_requests;
mod listing;

#[cfg(feature = "api")]
pub use batch_requests::{BatchRequests, MAX_BATCH_IDS};
pub use listing::{Keyset, ListPage, ListSort, Listed, SortDirection};
