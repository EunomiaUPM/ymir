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

//! The error of an insert: a duplicate key is a conflict, anything else a database error.

use sea_orm::{DbErr, SqlErr};
use ymir_core::errors::Errors;

use crate::entities::Key;
use crate::errors::{EntryKind, KeystoreErrors};

/// Maps a failed insert of `key`: an entry already there (another creation won) or `what` failed.
pub(super) fn create_error<'a>(
    kind: EntryKind,
    key: &'a Key,
    what: &'static str,
) -> impl FnOnce(DbErr) -> Errors + 'a {
    move |e| match e.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => Errors::entry_already_exists(kind, key),
        _ => Errors::db(what).with_source(e),
    }
}
