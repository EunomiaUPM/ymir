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

use std::sync::Arc;

use async_trait::async_trait;
use ymir_core::errors::Outcome;

use super::{UnitOfWork, UnitOfWorkFactoryTrait};

/// A context whose repositories and event sinks can be bound to a [`UnitOfWork`].
#[async_trait]
pub trait ScopedContextTrait: Send + Sync + Sized + 'static {
    /// The context bound to `uow` (itself, in autocommit).
    fn scoped(self: &Arc<Self>, uow: &UnitOfWork) -> Arc<Self>;

    /// The factory of this context's units of work.
    fn units(&self) -> &Arc<dyn UnitOfWorkFactoryTrait>;

    /// Runs `work` in a unit of work (joining the open one, if scoped) and commits it on success.
    async fn atomically<T, F, Fut>(self: &Arc<Self>, work: F) -> Outcome<T>
    where
        F: FnOnce(Arc<Self>) -> Fut + Send,
        Fut: Future<Output = Outcome<T>> + Send,
        T: Send,
    {
        let uow = self.units().begin().await?;
        match work(self.scoped(&uow)).await {
            Ok(value) => {
                uow.commit().await?;
                Ok(value)
            }
            Err(err) => {
                let _ = uow.rollback().await;
                Err(err)
            }
        }
    }
}
