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

//! Required fields: the builders' `Missing`/`Present` type-state, and the check at runtime.

use crate::errors::{Errors, MissingAction, Outcome};

// ===== Type-state markers ========================================================================

/// Type-state of a required builder field not set yet.
pub struct Missing;

/// Type-state of a required builder field already set.
pub struct Present;

// ===== Runtime check =============================================================================

/// The value, or a 412 naming the field: for fields of stored records that a previous step fills
/// (a missing field in a request is a 400, not this).
pub fn require_field<T>(opt: Option<T>, field: &str) -> Outcome<T> {
    opt.ok_or_else(|| {
        Errors::missing_action(
            MissingAction::Unknown,
            format!("Required field '{}' is missing", field),
        )
    })
}
