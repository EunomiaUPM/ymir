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

//! Unit tests for `Executor`, `UnitOfWork`, and `ScopedContextTrait` using `MockDatabase`.

use std::sync::{Arc, Mutex};

use sea_orm::{ConnectionTrait, DatabaseBackend, DbErr, MockDatabase, MockExecResult, Statement};
use ymir_core::errors::Errors;

use super::{
    JoinedUnitOfWorkFactory, ScopedContextTrait, SeaOrmUnitOfWorkFactory, UnitOfWork,
    UnitOfWorkFactoryTrait,
};

/// Autocommit UoW exposes no executor, runs hooks in FIFO order on commit, and discards them on rollback.
#[tokio::test]
async fn autocommit_runs_hooks_in_order_and_discards_on_rollback() {
    let uow = UnitOfWork::autocommit();
    assert!(uow.executor().is_none());

    let log = Arc::new(Mutex::new(Vec::new()));
    let l1 = log.clone();
    let l2 = log.clone();
    uow.on_commit(move || l1.lock().unwrap().push(1));
    uow.on_commit(move || l2.lock().unwrap().push(2));
    uow.commit().await.unwrap();
    assert_eq!(*log.lock().unwrap(), vec![1, 2]);

    let aborted = UnitOfWork::autocommit();
    let l3 = log.clone();
    aborted.on_commit(move || l3.lock().unwrap().push(3));
    aborted.rollback().await.unwrap();
    assert_eq!(*log.lock().unwrap(), vec![1, 2]);
}

/// Owner UoW commits transaction and runs both owner and joined hooks only when the owner commits.
#[tokio::test]
async fn owner_and_joined_uow_share_transaction_and_run_hooks_on_owner_commit() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_results([MockExecResult {
            last_insert_id: 1,
            rows_affected: 1,
        }])
        .into_connection();

    let factory = SeaOrmUnitOfWorkFactory::new(db);
    let owner = factory.begin().await.unwrap();
    assert!(owner.executor().is_some());

    let log = Arc::new(Mutex::new(Vec::new()));
    let l_owner = log.clone();
    owner.on_commit(move || l_owner.lock().unwrap().push("owner"));

    {
        let joined_factory = JoinedUnitOfWorkFactory::new(&owner);
        let joined = joined_factory.begin().await.unwrap();
        let exec = joined.executor().unwrap();
        exec.execute(Statement::from_string(
            DatabaseBackend::Postgres,
            "INSERT INTO t VALUES (1)",
        ))
        .await
        .unwrap();
        let l_joined = log.clone();
        joined.on_commit(move || l_joined.lock().unwrap().push("joined"));
        joined.commit().await.unwrap();
        // Joined commit must not fire hooks prematurely before owner commits.
        assert!(log.lock().unwrap().is_empty());
    }

    owner.commit().await.unwrap();
    assert_eq!(*log.lock().unwrap(), vec!["owner", "joined"]);
}

/// Any failed SQL statement inside `Executor::Tx` poisons the transaction so `commit` rejects and rolls back.
#[tokio::test]
async fn failed_sql_statement_poisons_transaction_and_blocks_commit() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_errors([DbErr::Custom("duplicate key".to_string())])
        .into_connection();

    let uow = UnitOfWork::begin(&db).await.unwrap();
    let fired = Arc::new(Mutex::new(false));
    let f = fired.clone();
    uow.on_commit(move || *f.lock().unwrap() = true);

    {
        let exec = uow.executor().unwrap();
        let _ = exec
            .execute(Statement::from_string(
                DatabaseBackend::Postgres,
                "INSERT INTO t VALUES (1)",
            ))
            .await;
        assert!(exec.is_failed());
    }

    let err = uow
        .commit()
        .await
        .expect_err("poisoned tx must fail commit");
    assert!(matches!(err, Errors::DatabaseError { .. }));
    assert!(!*fired.lock().unwrap());
}

/// Holding an `Executor` clone past `commit` fails loudly instead of silently losing commit control.
#[tokio::test]
async fn leaked_executor_reference_causes_commit_to_fail_cleanly() {
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    let uow = UnitOfWork::begin(&db).await.unwrap();
    let _leaked = uow.executor().unwrap().clone();

    let err = uow
        .commit()
        .await
        .expect_err("retained executor must block commit");
    assert!(err.reason().contains("still held"));
}

struct DummyContext {
    units: Arc<dyn UnitOfWorkFactoryTrait>,
}

impl ScopedContextTrait for DummyContext {
    fn scoped(self: &Arc<Self>, uow: &UnitOfWork) -> Arc<Self> {
        if uow.executor().is_none() {
            return self.clone();
        }
        Arc::new(Self {
            units: Arc::new(JoinedUnitOfWorkFactory::new(uow)),
        })
    }

    fn units(&self) -> &Arc<dyn UnitOfWorkFactoryTrait> {
        &self.units
    }
}

/// Nested `ScopedContextTrait::atomically` joins the outer transaction and commits once at the root.
#[tokio::test]
async fn nested_atomically_joins_outer_transaction_and_commits_cleanly() {
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    let ctx = Arc::new(DummyContext {
        units: Arc::new(SeaOrmUnitOfWorkFactory::new(db)),
    });

    let val = ctx
        .atomically(|inner| async move { inner.atomically(|_| async move { Ok(42) }).await })
        .await
        .unwrap();
    assert_eq!(val, 42);
}

/// `DidPostgresRepo::set_default_id` checks target existence before clearing the current default DID.
#[tokio::test]
async fn set_default_did_missing_target_returns_404_without_clearing_existing_default() {
    use crate::entities::wallet::did;
    use crate::repo::postgres::wallet::DidPostgresRepo;
    use crate::repo::traits::wallet::DidRepoTrait;

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<did::Model>::new()])
        .into_connection();

    let repo = DidPostgresRepo::new(db);
    // MockDatabase has zero exec results queued: any premature UPDATE would panic immediately.
    let err = repo.set_default_id("non-existent-did").await.unwrap_err();
    assert_eq!(err.info().status_code, 404);
}
