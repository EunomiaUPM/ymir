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

//! An owner scope of ymir-oauth as a `WHERE` condition.

use sea_orm::ColumnTrait;
use sea_orm::sea_query::Condition;
use ymir_core::types::access::{RolePath, SYSTEM_USER_ID, Visibility};
use ymir_oauth::OwnerScope;

use crate::repo::sea_orm::Like;

/// [`OwnerScope`] over a table's owner columns.
pub trait OwnerScopeExt {
    /// The scope as a `WHERE` condition over a table's owner columns.
    fn condition<C: ColumnTrait>(&self, user_col: C, role_col: C, visibility_col: C) -> Condition;
}

impl OwnerScopeExt for OwnerScope {
    fn condition<C: ColumnTrait>(&self, user_col: C, role_col: C, visibility_col: C) -> Condition {
        match self {
            Self::All => Condition::all(),
            Self::OwnedBy(owner) => Condition::all().add(user_col.eq(owner.as_str())),
            Self::Acting { user_id, role } => acting_condition(user_id, role, user_col, role_col),
            Self::Seeing { user_id, role } => Condition::any()
                .add(acting_condition(user_id, role, user_col, role_col))
                .add(visibility_col.ne(Visibility::Private)),
        }
    }
}

/// `OwnershipTrait::acts_on` for a non-root user as a condition: its own records, those under a
/// role below its own, and those nobody created under its very role.
fn acting_condition<C: ColumnTrait>(
    user_id: &str,
    role: &RolePath,
    user_col: C,
    role_col: C,
) -> Condition {
    Condition::any()
        .add(user_col.eq(user_id))
        .add(role_col.like(Like::below(role)))
        .add(
            Condition::all()
                .add(user_col.eq(SYSTEM_USER_ID))
                .add(role_col.eq(role.as_str())),
        )
}
