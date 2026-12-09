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

//! Transactional and autocommit units of work, factories, and `ScopedContextTrait::atomically`.

use std::future::Future;
use std::sync::{Arc, Mutex};

use sea_orm::{DatabaseConnection, TransactionTrait};
use ymir_core::errors::{Errors, Outcome};

use super::executor::{Executor, TxCell};

type CommitHook = Box<dyn FnOnce() + Send>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnitKind {
    Autocommit,
    Owner,
    Joined,
}

/// Groups all database writes and post-commit callbacks of one use case or flow transition.
pub struct UnitOfWork {
    exec: Option<Executor>,
    hooks: Arc<Mutex<Vec<CommitHook>>>,
    kind: UnitKind,
}

impl Default for UnitOfWork {
    fn default() -> Self {
        Self::autocommit()
    }
}

impl UnitOfWork {
    /// Unit of work without a SQL transaction (crate unit tests and read-only phases).
    pub fn autocommit() -> Self {
        Self {
            exec: None,
            hooks: Arc::new(Mutex::new(Vec::new())),
            kind: UnitKind::Autocommit,
        }
    }

    /// Opens a real SQL transaction owned by this unit of work.
    pub async fn begin(db: &DatabaseConnection) -> Outcome<Self> {
        let tx = db
            .begin()
            .await
            .map_err(|e| Errors::db("failed to begin SQL transaction", Some(Box::new(e))))?;
        Ok(Self {
            exec: Some(Executor::Tx(Arc::new(TxCell::new(tx)))),
            hooks: Arc::new(Mutex::new(Vec::new())),
            kind: UnitKind::Owner,
        })
    }

    /// Joins an already-open unit of work: shares its transaction and commit hooks without committing early.
    pub fn join(&self) -> Self {
        Self {
            exec: self.exec.clone(),
            hooks: self.hooks.clone(),
            kind: UnitKind::Joined,
        }
    }

    /// Active transactional `Executor`, or `None` in autocommit mode.
    pub fn executor(&self) -> Option<&Executor> {
        self.exec.as_ref()
    }

    /// Registers `hook` to run in FIFO order once the owning unit of work commits.
    pub fn on_commit(&self, hook: impl FnOnce() + Send + 'static) {
        self.hooks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(Box::new(hook));
    }

    /// Commits the transaction (when owner) and runs registered post-commit callbacks.
    pub async fn commit(self) -> Outcome<()> {
        match self.kind {
            UnitKind::Joined => Ok(()),
            UnitKind::Autocommit => {
                Self::drain_and_run_hooks(&self.hooks);
                Ok(())
            }
            UnitKind::Owner => {
                let Some(Executor::Tx(cell)) = self.exec else {
                    Self::drain_and_run_hooks(&self.hooks);
                    return Ok(());
                };
                let failed = cell.is_failed();
                let Ok(cell) = Arc::try_unwrap(cell) else {
                    Self::clear_hooks(&self.hooks);
                    return Err(Errors::db(
                        "cannot commit unit of work: a transaction reference is still held",
                        None,
                    ));
                };
                if failed {
                    Self::clear_hooks(&self.hooks);
                    let _ = cell.into_tx().rollback().await;
                    return Err(Errors::db(
                        "cannot commit unit of work: a SQL statement failed inside the transaction",
                        None,
                    ));
                }
                cell.into_tx()
                    .commit()
                    .await
                    .map_err(|e| Errors::db("failed to commit SQL transaction", Some(Box::new(e))))?;
                Self::drain_and_run_hooks(&self.hooks);
                Ok(())
            }
        }
    }

    /// Rolls back the transaction (or poisons the owner when joined) and discards commit hooks.
    pub async fn rollback(self) -> Outcome<()> {
        match self.kind {
            UnitKind::Autocommit => {
                Self::clear_hooks(&self.hooks);
                Ok(())
            }
            UnitKind::Joined => {
                if let Some(exec) = &self.exec {
                    exec.mark_failed();
                }
                Ok(())
            }
            UnitKind::Owner => {
                Self::clear_hooks(&self.hooks);
                if let Some(Executor::Tx(cell)) = self.exec {
                    if let Ok(cell) = Arc::try_unwrap(cell) {
                        cell.into_tx().rollback().await.map_err(|e| {
                            Errors::db("failed to roll back SQL transaction", Some(Box::new(e)))
                        })?;
                    }
                }
                Ok(())
            }
        }
    }

    fn drain_and_run_hooks(hooks: &Mutex<Vec<CommitHook>>) {
        let pending: Vec<CommitHook> = std::mem::take(
            &mut *hooks
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        );
        for hook in pending {
            hook();
        }
    }

    fn clear_hooks(hooks: &Mutex<Vec<CommitHook>>) {
        hooks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
    }
}

/// Factory opening one [`UnitOfWork`] per flow transition or service write.
#[async_trait::async_trait]
pub trait UnitOfWorkFactoryTrait: Send + Sync {
    async fn begin(&self) -> Outcome<UnitOfWork>;
}

/// Factory of non-transactional units of work for lightweight crate tests.
pub struct AutocommitUnitOfWorkFactory;

#[async_trait::async_trait]
impl UnitOfWorkFactoryTrait for AutocommitUnitOfWorkFactory {
    async fn begin(&self) -> Outcome<UnitOfWork> {
        Ok(UnitOfWork::autocommit())
    }
}

/// Factory opening real SQL transactions over a shared `DatabaseConnection`.
#[derive(Clone)]
pub struct SeaOrmUnitOfWorkFactory {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmUnitOfWorkFactory {
    pub fn new(db: impl Into<Arc<DatabaseConnection>>) -> Self {
        Self { db: db.into() }
    }
}

#[async_trait::async_trait]
impl UnitOfWorkFactoryTrait for SeaOrmUnitOfWorkFactory {
    async fn begin(&self) -> Outcome<UnitOfWork> {
        UnitOfWork::begin(&self.db).await
    }
}

/// Factory joining a parent [`UnitOfWork`] so nested `atomically` calls share one transaction.
pub struct JoinedUnitOfWorkFactory {
    parent: UnitOfWork,
}

impl JoinedUnitOfWorkFactory {
    pub fn new(parent: &UnitOfWork) -> Self {
        Self {
            parent: parent.join(),
        }
    }
}

#[async_trait::async_trait]
impl UnitOfWorkFactoryTrait for JoinedUnitOfWorkFactory {
    async fn begin(&self) -> Outcome<UnitOfWork> {
        Ok(self.parent.join())
    }
}

/// Context rebinding repositories and event sinks onto an active [`UnitOfWork`].
#[async_trait::async_trait]
pub trait ScopedContextTrait: Send + Sync + Sized + 'static {
    /// Returns a context scoped to `uow` (or `self.clone()` in autocommit mode).
    fn scoped(self: &Arc<Self>, uow: &UnitOfWork) -> Arc<Self>;

    /// Returns the unit-of-work factory configured on this context.
    fn units(&self) -> &Arc<dyn UnitOfWorkFactoryTrait>;

    /// Executes `work` inside a unit of work (joining an already-open one when scoped) and commits.
    async fn atomically<T, F, Fut>(self: &Arc<Self>, work: F) -> Outcome<T>
    where
        F: FnOnce(Arc<Self>) -> Fut + Send,
        Fut: Future<Output = Outcome<T>> + Send,
        T: Send,
    {
        let uow = self.units().begin().await?;
        let scoped_ctx = self.scoped(&uow);
        let result = work(scoped_ctx).await;
        match result {
            Ok(val) => {
                uow.commit().await?;
                Ok(val)
            }
            Err(err) => {
                let _ = uow.rollback().await;
                Err(err)
            }
        }
    }
}
