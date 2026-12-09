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

use ymir_core::errors::{AnyError, DomainError, ErrorClass, Errors};

/// Failure of the Vault or of reading its secrets.
#[derive(Debug)]
pub struct VaultError {
    pub reason: String,
}

impl Display for VaultError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl std::error::Error for VaultError {}

impl DomainError for VaultError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Internal
    }
    fn code(&self) -> u16 {
        5600
    }
    fn message(&self) -> &'static str {
        "Vault Error"
    }
}

/// `Errors::vault(...)`, available with this trait in scope.
pub trait VaultErrors {
    /// A [`VaultError`] with its reason and, optionally, its source.
    fn vault(reason: impl Into<String>, source: Option<AnyError>) -> Errors;
}

impl VaultErrors for Errors {
    fn vault(reason: impl Into<String>, source: Option<AnyError>) -> Errors {
        Errors::domain(VaultError { reason: reason.into() }).with_boxed_source(source)
    }
}
