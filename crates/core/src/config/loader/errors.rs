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

use crate::errors::{DomainError, ErrorClass, Errors};

/// Configuration that is missing or does not allow what was asked.
#[derive(Debug)]
pub enum ConfigError {
    /// An environment variable is missing or malformed.
    EnvVar { reason: String },
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::EnvVar { reason } => {
                write!(f, "{}", reason)
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl DomainError for ConfigError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Internal
    }
    fn code(&self) -> u16 {
        match self {
            ConfigError::EnvVar { .. } => 5300,
        }
    }
    fn message(&self) -> &'static str {
        match self {
            ConfigError::EnvVar { .. } => "Environment Variable Error",
        }
    }
}

/// `Errors::env_var(...)`, available with this trait in scope.
pub trait ConfigErrors {
    /// A [`ConfigError::EnvVar`] with its reason.
    fn env_var(reason: impl Into<String>) -> Errors;
}

impl ConfigErrors for Errors {
    fn env_var(reason: impl Into<String>) -> Errors {
        Errors::domain(ConfigError::EnvVar {
            reason: reason.into(),
        })
    }
}
