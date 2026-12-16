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

//! Keyset paging for a SeaORM `Select`, on the same condition as the repositories.

use std::borrow::Borrow;

use sea_orm::sea_query::{Expr, SimpleExpr};
use sea_orm::{ColumnTrait, EntityTrait, Order, QueryFilter, QueryOrder, QuerySelect, Select};

use crate::repo::sea_orm::keyset_condition;

use super::{Page, Sort};

/// Cursor or page-index paging for a `Select`, ordered by a timestamp and the id.
pub trait SelectCursorExt<E: EntityTrait> {
    /// Orders by `(time_col, id_col)` and resumes after the cursor, or skips to `page.page`.
    ///
    /// Validate the page first ([`Page::validate`]): an invalid cursor here yields an empty page.
    fn apply_cursor_pagination_with_tie_break<C: ColumnTrait, Id: ColumnTrait, S: Borrow<Sort>>(
        self,
        page: &Page,
        sort: S,
        time_col: C,
        id_col: Id,
    ) -> Self;
}

impl<E: EntityTrait> SelectCursorExt<E> for Select<E> {
    fn apply_cursor_pagination_with_tie_break<C: ColumnTrait, Id: ColumnTrait, S: Borrow<Sort>>(
        self,
        page: &Page,
        sort: S,
        time_col: C,
        id_col: Id,
    ) -> Self {
        let direction = sort.borrow().direction();
        let select = match page.keyset() {
            Ok(Some(after)) => {
                let timestamp = Expr::col(time_col.as_column_ref()).into();
                self.filter(keyset_condition(timestamp, id_col, direction, &after))
            }
            Ok(None) => match page.page {
                Some(index) if index > 1 => {
                    self.offset(u64::from(index - 1) * u64::from(page.limit))
                }
                _ => self,
            },
            Err(_) => self.filter(SimpleExpr::from(Expr::val(false))),
        };
        let order = Order::from(direction);
        select
            .order_by(time_col, order.clone())
            .order_by(id_col, order)
            .limit(u64::from(page.limit))
    }
}
