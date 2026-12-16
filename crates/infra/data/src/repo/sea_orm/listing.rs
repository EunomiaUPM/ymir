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

//! Keyset pagination shared by the sea-orm repositories and `SelectCursorExt`.

use sea_orm::sea_query::{Condition, Expr, SimpleExpr};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Select,
};

use crate::{Keyset, ListPage, Listed, SortDirection};
use ymir_core::errors::{Errors, Outcome};

/// Runs a filtered listing as one page in the database, never in memory.
pub struct KeysetPager;

impl KeysetPager {
    /// Counts the rows matching `select`, then fetches the page ordered by `(timestamp, id)`
    /// that starts right after `page.after`.
    pub async fn fetch<E>(
        db: &DatabaseConnection,
        select: Select<E>,
        timestamp: SimpleExpr,
        id: E::Column,
        page: &ListPage,
    ) -> Outcome<Listed<E::Model>>
    where
        E: EntityTrait,
        E::Model: Sync,
    {
        let total = select
            .clone()
            .count(db)
            .await
            .map_err(|e| Errors::db("Unable to count listing").with_source(e))?;

        let select = match &page.after {
            Some(after) => select.filter(keyset_condition(
                timestamp.clone(),
                id,
                page.direction,
                after,
            )),
            None => select,
        };
        let order = Order::from(page.direction);
        let items = select
            .order_by(timestamp, order.clone())
            .order_by(id, order)
            .limit(page.limit)
            .all(db)
            .await
            .map_err(|e| Errors::db("Unable to fetch listing page").with_source(e))?;
        Ok(Listed { items, total })
    }
}

/// Rows strictly past `after` in `direction`: a later timestamp, or the same one and a later id.
pub(crate) fn keyset_condition<C: ColumnTrait>(
    timestamp: SimpleExpr,
    id: C,
    direction: SortDirection,
    after: &Keyset,
) -> Condition {
    let ts = || Expr::expr(timestamp.clone());
    let (past_ts, past_id) = match direction {
        SortDirection::Asc => (ts().gt(after.timestamp), id.gt(after.id.clone())),
        SortDirection::Desc => (ts().lt(after.timestamp), id.lt(after.id.clone())),
    };
    Condition::any()
        .add(past_ts)
        .add(Condition::all().add(ts().eq(after.timestamp)).add(past_id))
}

impl From<SortDirection> for Order {
    fn from(direction: SortDirection) -> Self {
        match direction {
            SortDirection::Asc => Order::Asc,
            SortDirection::Desc => Order::Desc,
        }
    }
}
