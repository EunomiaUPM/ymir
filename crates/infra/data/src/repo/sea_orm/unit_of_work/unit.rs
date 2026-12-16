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

use std::sync::{Arc, Mutex};

use sea_orm::{DatabaseConnection, TransactionTrait};
use ymir_core::errors::{Errors, Outcome};

use super::{Executor, TxCell};

type CommitHook = Box<dyn FnOnce() + Send>;

/// Whether a unit of work has no transaction, owns one, or joins another's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnitKind {
    Autocommit,
    Owner,
    Joined,
}

/// The writes of one use case or flow step, with the callbacks to run once they commit.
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
    /// A unit of work without a transaction: each write commits on its own.
    pub fn autocommit() -> Self {
        Self {
            exec: None,
            hooks: Arc::new(Mutex::new(Vec::new())),
            kind: UnitKind::Autocommit,
        }
    }

    /// Opens a transaction owned by this unit of work.
    pub async fn begin(db: &DatabaseConnection) -> Outcome<Self> {
        let tx = db
            .begin()
            .await
            .map_err(|e| Errors::db("Unable to begin the transaction").with_source(e))?;
        Ok(Self {
            exec: Some(Executor::Tx(Arc::new(TxCell::new(tx)))),
            hooks: Arc::new(Mutex::new(Vec::new())),
            kind: UnitKind::Owner,
        })
    }

    /// Joins this unit of work: same transaction and callbacks, but only the owner commits.
    pub fn join(&self) -> Self {
        Self {
            exec: self.exec.clone(),
            hooks: self.hooks.clone(),
            kind: UnitKind::Joined,
        }
    }

    /// The transaction to run the writes on, or `None` in autocommit.
    pub fn executor(&self) -> Option<&Executor> {
        self.exec.as_ref()
    }

    /// Adds `hook` to run, in order of arrival, once the owner commits.
    pub fn on_commit(&self, hook: impl FnOnce() + Send + 'static) {
        lock(&self.hooks).push(Box::new(hook));
    }

    /// Commits the transaction if this unit owns it, then runs the callbacks.
    pub async fn commit(self) -> Outcome<()> {
        match self.kind {
            UnitKind::Joined => Ok(()),
            UnitKind::Autocommit => {
                run_hooks(&self.hooks);
                Ok(())
            }
            UnitKind::Owner => {
                if let Some(Executor::Tx(cell)) = self.exec {
                    commit_owned(cell, &self.hooks).await?;
                }
                run_hooks(&self.hooks);
                Ok(())
            }
        }
    }

    /// Rolls back the transaction (a joined unit marks it as failed) and drops the callbacks.
    pub async fn rollback(self) -> Outcome<()> {
        match self.kind {
            UnitKind::Autocommit => {
                lock(&self.hooks).clear();
                Ok(())
            }
            UnitKind::Joined => {
                if let Some(exec) = &self.exec {
                    exec.mark_failed();
                }
                Ok(())
            }
            UnitKind::Owner => {
                lock(&self.hooks).clear();
                if let Some(Executor::Tx(cell)) = self.exec
                    && let Ok(cell) = Arc::try_unwrap(cell)
                {
                    cell.into_tx().rollback().await.map_err(|e| {
                        Errors::db("Unable to roll back the transaction").with_source(e)
                    })?;
                }
                Ok(())
            }
        }
    }
}

/// Commits the owner's transaction; rolls it back and drops the callbacks if a statement failed.
async fn commit_owned(cell: Arc<TxCell>, hooks: &Mutex<Vec<CommitHook>>) -> Outcome<()> {
    let Ok(cell) = Arc::try_unwrap(cell) else {
        lock(hooks).clear();
        return Err(Errors::db(
            "Unable to commit the unit of work: a transaction reference is still held",
        ));
    };
    if cell.is_failed() {
        lock(hooks).clear();
        let _ = cell.into_tx().rollback().await;
        return Err(Errors::db(
            "Unable to commit the unit of work: a statement failed inside the transaction",
        ));
    }
    cell.into_tx()
        .commit()
        .await
        .map_err(|e| Errors::db("Unable to commit the transaction").with_source(e))
}

/// Runs the callbacks in order of arrival and empties the list.
fn run_hooks(hooks: &Mutex<Vec<CommitHook>>) {
    let pending = std::mem::take(&mut *lock(hooks));
    for hook in pending {
        hook();
    }
}

/// The callbacks, even if a panicking hook poisoned the lock.
fn lock(hooks: &Mutex<Vec<CommitHook>>) -> std::sync::MutexGuard<'_, Vec<CommitHook>> {
    hooks
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
