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

//! Where a repository runs its SQL: the pool, or a transaction that remembers a failed statement.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbBackend, DbErr, ExecResult,
    QueryResult, Statement,
};

/// An open transaction that remembers whether a statement failed (Postgres refuses to commit it).
pub struct TxCell {
    tx: DatabaseTransaction,
    failed: AtomicBool,
}

impl TxCell {
    /// Wraps a transaction just opened.
    pub fn new(tx: DatabaseTransaction) -> Self {
        Self {
            tx,
            failed: AtomicBool::new(false),
        }
    }

    /// Marks the transaction as failed, so its commit rolls it back.
    pub fn mark_failed(&self) {
        self.failed.store(true, Ordering::SeqCst);
    }

    /// Whether a statement run on the transaction failed.
    pub fn is_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    /// The transaction itself, to commit it or roll it back.
    pub fn into_tx(self) -> DatabaseTransaction {
        self.tx
    }
}

/// The connection a sea-orm repository runs on: the pool, or a transaction shared with others.
#[derive(Clone)]
pub enum Executor {
    Pool(DatabaseConnection),
    Tx(Arc<TxCell>),
}

impl Executor {
    /// Whether this is a transaction where a statement already failed.
    pub fn is_failed(&self) -> bool {
        match self {
            Self::Pool(_) => false,
            Self::Tx(cell) => cell.is_failed(),
        }
    }

    /// Marks the transaction as failed; does nothing on the pool.
    pub fn mark_failed(&self) {
        if let Self::Tx(cell) = self {
            cell.mark_failed();
        }
    }
}

impl From<DatabaseConnection> for Executor {
    fn from(db: DatabaseConnection) -> Self {
        Self::Pool(db)
    }
}

#[async_trait]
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
