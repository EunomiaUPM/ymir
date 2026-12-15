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

mod class;
mod constructors;
mod core;
mod domain;
mod helpers;
mod invalid_section;
mod not_found;
#[cfg(feature = "axum")]
mod response;
mod sub_errors;

pub use class::ErrorClass;
pub use core::{ErrorBase, Errors};
pub use domain::DomainError;
pub use invalid_section::{EditableErrors, InvalidSection};
pub use not_found::{NotFoundExt, ResourceError};
pub use sub_errors::{BadFormat, ErrorInfo, ErrorReason, HttpContext, MissingAction, PetitionFailure};

#[cfg(feature = "axum")]
use axum::response::Response;

/// Any error, boxed: the `source` of an [`Errors`].
pub type AnyError = Box<dyn std::error::Error + Send + Sync>;

/// Result of the logic, failing with [`Errors`].
pub type Outcome<T> = Result<T, Errors>;

/// Result of an axum handler, failing with [`Errors`]; `Ok` is a [`Response`] by default.
#[cfg(feature = "axum")]
pub type AppResult<T = Response> = Result<T, Errors>;

/// Database driver errors, turned into [`Errors::DatabaseError`] with the driver's error as `source`.
pub trait RepoIntoErrors: std::error::Error + Send + Sync + 'static {
    /// The error as [`Errors::DatabaseError`].
    fn into_errors(self) -> Errors
    where
        Self: Sized,
    {
        Errors::db(self.to_string()).with_source(self)
    }
}
