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

use async_trait::async_trait;
use ymir_core::errors::Outcome;

use super::{UnitOfWork, UnitOfWorkFactoryTrait};

/// Units of work that join a parent one, so nested `atomically` calls share its transaction.
pub struct JoinedUnitOfWorkFactory {
    parent: UnitOfWork,
}

impl JoinedUnitOfWorkFactory {
    /// The factory that joins `parent`.
    pub fn new(parent: &UnitOfWork) -> Self {
        Self {
            parent: parent.join(),
        }
    }
}

#[async_trait]
impl UnitOfWorkFactoryTrait for JoinedUnitOfWorkFactory {
    async fn begin(&self) -> Outcome<UnitOfWork> {
        Ok(self.parent.join())
    }
}
