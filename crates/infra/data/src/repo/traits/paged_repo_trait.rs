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

use async_trait::async_trait;
use ymir_core::errors::Outcome;

use crate::{ListPage, Listed};

/// Tables listed page by page in the database, through their own filter.
#[async_trait]
pub trait PagedRepoTrait: Send + Sync {
    type Filter: Sync;
    type Item: Send;

    /// One page of the rows `filter` matches, plus how many match overall.
    async fn find_page(
        &self,
        filter: &Self::Filter,
        page: &ListPage,
    ) -> Outcome<Listed<Self::Item>>;
}
