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

//! The repositories on sea-orm (Postgres, SQLite): one generic [`SeaOrmRepo`] per table, with the
//! CRUD written once and each table's queries in its own file; and the [`UnitOfWork`] around them.

mod like;
mod listing;
#[cfg(feature = "oauth")]
mod owner_scope_ext;
mod pool;
#[cfg(feature = "received")]
mod received;
mod repo;
#[cfg(feature = "sent")]
mod sent;
#[cfg(feature = "shared")]
mod shared;
mod unit_of_work;
#[cfg(feature = "wallet")]
mod wallet;

pub use like::Like;
pub use listing::KeysetPager;
#[cfg(feature = "api")]
pub(crate) use listing::keyset_condition;
#[cfg(feature = "oauth")]
pub use owner_scope_ext::OwnerScopeExt;
pub use pool::connect_pool;
pub use repo::SeaOrmRepo;
#[cfg(feature = "shared")]
pub(crate) use repo::overwrite;
pub use unit_of_work::{
    AutocommitUnitOfWorkFactory, Executor, JoinedUnitOfWorkFactory, ScopedContextTrait,
    SeaOrmUnitOfWorkFactory, TxCell, UnitOfWork, UnitOfWorkFactoryTrait,
};
