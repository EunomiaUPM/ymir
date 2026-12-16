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

//! Errors of the keystore: an entry that is not there, is already there, or changed meanwhile.

use std::fmt::{Display, Formatter};

use ymir_core::errors::{DomainError, ErrorClass, Errors};

use crate::entities::{Key, Version};

/// What kind of entry an error is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Parameter,
    Secret,
}

impl Display for EntryKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EntryKind::Parameter => "Parameter",
            EntryKind::Secret => "Secret",
        })
    }
}

/// A keystore entry that is not there, is already there, or changed since it was read.
#[derive(Debug)]
pub enum KeystoreError {
    NotFound {
        kind: EntryKind,
        key: String,
    },
    AlreadyExists {
        kind: EntryKind,
        key: String,
    },
    VersionConflict {
        kind: EntryKind,
        key: String,
        expected: u64,
        actual: u64,
    },
}

impl Display for KeystoreError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound { kind, key } => write!(f, "{kind} {key} not found"),
            Self::AlreadyExists { kind, key } => write!(f, "{kind} {key} already exists"),
            Self::VersionConflict {
                kind,
                key,
                expected,
                actual,
            } => write!(
                f,
                "{kind} {key} changed meanwhile: version {actual}, expected {expected}; read it again"
            ),
        }
    }
}

impl std::error::Error for KeystoreError {}

impl DomainError for KeystoreError {
    fn class(&self) -> ErrorClass {
        match self {
            Self::NotFound { .. } => ErrorClass::NotFound,
            Self::AlreadyExists { .. } | Self::VersionConflict { .. } => ErrorClass::Conflict,
        }
    }

    fn code(&self) -> u16 {
        match self {
            Self::NotFound { .. } => 4910,
            Self::AlreadyExists { .. } => 4920,
            Self::VersionConflict { .. } => 4930,
        }
    }

    fn message(&self) -> &'static str {
        match self {
            Self::NotFound { .. } => "Keystore entry not found",
            Self::AlreadyExists { .. } => "Keystore entry already exists",
            Self::VersionConflict { .. } => "Keystore entry changed meanwhile",
        }
    }
}

/// `Errors::entry_not_found(...)`, `Errors::entry_already_exists(...)` and
/// `Errors::entry_version_conflict(...)`, available with this trait in scope.
pub trait KeystoreErrors {
    /// A [`KeystoreError::NotFound`].
    fn entry_not_found(kind: EntryKind, key: &Key) -> Errors;
    /// A [`KeystoreError::AlreadyExists`].
    fn entry_already_exists(kind: EntryKind, key: &Key) -> Errors;
    /// A [`KeystoreError::VersionConflict`]: `expected` is what the caller read, `actual` what is stored.
    fn entry_version_conflict(
        kind: EntryKind,
        key: &Key,
        expected: Version,
        actual: Version,
    ) -> Errors;
}

impl KeystoreErrors for Errors {
    fn entry_not_found(kind: EntryKind, key: &Key) -> Errors {
        Errors::domain(KeystoreError::NotFound {
            kind,
            key: key.to_string(),
        })
    }

    fn entry_already_exists(kind: EntryKind, key: &Key) -> Errors {
        Errors::domain(KeystoreError::AlreadyExists {
            kind,
            key: key.to_string(),
        })
    }

    fn entry_version_conflict(
        kind: EntryKind,
        key: &Key,
        expected: Version,
        actual: Version,
    ) -> Errors {
        Errors::domain(KeystoreError::VersionConflict {
            kind,
            key: key.to_string(),
            expected: expected.value(),
            actual: actual.value(),
        })
    }
}
