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

// First: the macros of `repo_mock` are only seen by the modules declared after it.
#[cfg(feature = "mock")]
#[macro_use]
mod repo_mock;

mod crud_repo_trait;
#[cfg(all(feature = "api", any(feature = "received", feature = "sent")))]
mod grant_status_query;
mod paged_repo_trait;
#[cfg(feature = "received")]
pub mod received;
#[cfg(feature = "sent")]
pub mod sent;
#[cfg(feature = "shared")]
pub mod shared;
#[cfg(feature = "wallet")]
pub mod wallet;

pub use crud_repo_trait::CrudRepoTrait;
pub use paged_repo_trait::PagedRepoTrait;
