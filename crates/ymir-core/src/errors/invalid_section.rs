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

use super::{DomainError, ErrorClass, Errors};

/// A config section that breaks one of its rules ([`EditableTrait`](crate::types::EditableTrait)).
#[derive(Debug)]
pub struct InvalidSection {
    pub reason: String,
}

impl Display for InvalidSection {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl std::error::Error for InvalidSection {}

impl DomainError for InvalidSection {
    fn class(&self) -> ErrorClass {
        ErrorClass::Invalid
    }
    fn code(&self) -> u16 {
        4520
    }
    fn message(&self) -> &'static str {
        "Invalid Config Section"
    }
}

/// `Errors::invalid_section(...)`, available with this trait in scope.
pub trait EditableErrors {
    /// An [`InvalidSection`] with its reason.
    fn invalid_section(reason: impl Into<String>) -> Errors;
}

impl EditableErrors for Errors {
    fn invalid_section(reason: impl Into<String>) -> Errors {
        Errors::domain(InvalidSection { reason: reason.into() })
    }
}
