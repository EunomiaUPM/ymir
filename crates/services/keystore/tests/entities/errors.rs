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

//! KeystoreError: an entry that is missing is 404; one already there or changed meanwhile, 409.

use axum::http::StatusCode;
use ymir_core::errors::Errors;
use ymir_keystore::entities::{Key, Version};
use ymir_keystore::{EntryKind, KeystoreError, KeystoreErrors};

fn key() -> Key {
    Key::new("/secrets/api-token").unwrap()
}

/// A missing entry answers 404.
#[test]
fn not_found_is_404() {
    let error = Errors::entry_not_found(EntryKind::Secret, &key());
    assert_eq!(error.info().status_code, StatusCode::NOT_FOUND);
    assert!(matches!(
        error.downcast::<KeystoreError>(),
        Some(KeystoreError::NotFound { .. })
    ));
}

/// An entry already there answers 409.
#[test]
fn already_exists_is_409() {
    let error = Errors::entry_already_exists(EntryKind::Secret, &key());
    assert_eq!(error.info().status_code, StatusCode::CONFLICT);
    assert!(matches!(
        error.downcast::<KeystoreError>(),
        Some(KeystoreError::AlreadyExists { .. })
    ));
}

/// An entry changed since it was read answers 409.
#[test]
fn version_conflict_is_409() {
    let error = Errors::entry_version_conflict(
        EntryKind::Secret,
        &key(),
        Version::INITIAL,
        Version::new(2),
    );
    assert_eq!(error.info().status_code, StatusCode::CONFLICT);
    assert!(matches!(
        error.downcast::<KeystoreError>(),
        Some(KeystoreError::VersionConflict { .. })
    ));
}
