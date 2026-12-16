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

use std::fmt::{Display, Formatter};

use ymir_core::errors::{DomainError, ErrorClass, Errors};

/// Failure of a cache backend (Redis unreachable, a command refused).
#[derive(Debug)]
pub struct CacheError {
    pub reason: String,
}

impl Display for CacheError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl std::error::Error for CacheError {}

impl DomainError for CacheError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Internal
    }
    fn code(&self) -> u16 {
        5700
    }
    fn message(&self) -> &'static str {
        "Cache Error"
    }
}

/// `Errors::cache(...)`, available with this trait in scope.
pub trait CacheErrors {
    /// A [`CacheError`] with its reason.
    fn cache(reason: impl Into<String>) -> Errors;
}

impl CacheErrors for Errors {
    fn cache(reason: impl Into<String>) -> Errors {
        Errors::domain(CacheError {
            reason: reason.into(),
        })
    }
}
