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

//! SeaORM `ConnectionTrait` adapter over either a connection pool or an open SQL transaction.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbBackend, DbErr, ExecResult,
    QueryResult, Statement,
};

/// Shared transaction handle tracking whether any SQL statement failed (Postgres aborts aborted txs on commit).
pub struct TxCell {
    tx: DatabaseTransaction,
    failed: AtomicBool,
}

impl TxCell {
    /// Wraps a newly opened SeaORM transaction.
    pub fn new(tx: DatabaseTransaction) -> Self {
        Self {
            tx,
            failed: AtomicBool::new(false),
        }
    }

    /// Marks the transaction as poisoned so `UnitOfWork::commit` rejects and rolls back.
    pub fn mark_failed(&self) {
        self.failed.store(true, Ordering::SeqCst);
    }

    /// Whether any statement executed on this transaction returned an error.
    pub fn is_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    /// Unwraps the inner `DatabaseTransaction` for final `commit` or `rollback`.
    pub fn into_tx(self) -> DatabaseTransaction {
        self.tx
    }
}

/// Connection pool or active transaction passed into SeaORM repositories.
#[derive(Clone)]
pub enum Executor {
    Pool(Arc<DatabaseConnection>),
    Tx(Arc<TxCell>),
}

impl Executor {
    /// Whether this executor wraps an open SQL transaction.
    pub fn is_tx(&self) -> bool {
        matches!(self, Self::Tx(_))
    }

    /// Whether this executor is a transaction that has recorded a failed SQL statement.
    pub fn is_failed(&self) -> bool {
        match self {
            Self::Pool(_) => false,
            Self::Tx(cell) => cell.is_failed(),
        }
    }

    /// Explicitly marks an active transaction as failed.
    pub fn mark_failed(&self) {
        if let Self::Tx(cell) = self {
            cell.mark_failed();
        }
    }

    /// Returns the underlying pool connection when this executor is `Executor::Pool`.
    pub fn as_pool(&self) -> Option<&DatabaseConnection> {
        match self {
            Self::Pool(db) => Some(db.as_ref()),
            Self::Tx(_) => None,
        }
    }
}

impl From<DatabaseConnection> for Executor {
    fn from(db: DatabaseConnection) -> Self {
        Self::Pool(Arc::new(db))
    }
}

impl From<Arc<DatabaseConnection>> for Executor {
    fn from(db: Arc<DatabaseConnection>) -> Self {
        Self::Pool(db)
    }
}

impl From<&Arc<DatabaseConnection>> for Executor {
    fn from(db: &Arc<DatabaseConnection>) -> Self {
        Self::Pool(db.clone())
    }
}

#[async_trait::async_trait]
impl ConnectionTrait for Executor {
    fn get_database_backend(&self) -> DbBackend {
        match self {
            Self::Pool(db) => db.get_database_backend(),
            Self::Tx(cell) => cell.tx.get_database_backend(),
        }
    }

    async fn execute(&self, stmt: Statement) -> Result<ExecResult, DbErr> {
        match self {
            Self::Pool(db) => db.execute(stmt).await,
            Self::Tx(cell) => cell
                .tx
                .execute(stmt)
                .await
                .inspect_err(|_| cell.mark_failed()),
        }
    }

    async fn execute_unprepared(&self, sql: &str) -> Result<ExecResult, DbErr> {
        match self {
            Self::Pool(db) => db.execute_unprepared(sql).await,
            Self::Tx(cell) => cell
                .tx
                .execute_unprepared(sql)
                .await
                .inspect_err(|_| cell.mark_failed()),
        }
    }

    async fn query_one(&self, stmt: Statement) -> Result<Option<QueryResult>, DbErr> {
        match self {
            Self::Pool(db) => db.query_one(stmt).await,
            Self::Tx(cell) => cell
                .tx
                .query_one(stmt)
                .await
                .inspect_err(|_| cell.mark_failed()),
        }
    }

    async fn query_all(&self, stmt: Statement) -> Result<Vec<QueryResult>, DbErr> {
        match self {
            Self::Pool(db) => db.query_all(stmt).await,
            Self::Tx(cell) => cell
                .tx
                .query_all(stmt)
                .await
                .inspect_err(|_| cell.mark_failed()),
        }
    }

    fn support_returning(&self) -> bool {
        match self {
            Self::Pool(db) => db.support_returning(),
            Self::Tx(cell) => cell.tx.support_returning(),
        }
    }

    fn is_mock_connection(&self) -> bool {
        match self {
            Self::Pool(db) => db.is_mock_connection(),
            Self::Tx(cell) => cell.tx.is_mock_connection(),
        }
    }
}
