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

//! The unit of work: the writes of one use case in one transaction, and the callbacks that run once
//! it commits; the [`Executor`] the repositories run on, and the factories that open each unit.

mod autocommit_factory;
mod executor;
mod joined_factory;
mod scoped_context_trait;
mod sea_orm_factory;
mod unit;
mod unit_of_work_factory_trait;

pub use autocommit_factory::AutocommitUnitOfWorkFactory;
pub use executor::{Executor, TxCell};
pub use joined_factory::JoinedUnitOfWorkFactory;
pub use scoped_context_trait::ScopedContextTrait;
pub use sea_orm_factory::SeaOrmUnitOfWorkFactory;
pub use unit::UnitOfWork;
pub use unit_of_work_factory_trait::UnitOfWorkFactoryTrait;
