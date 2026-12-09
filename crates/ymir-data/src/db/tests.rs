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

//! Unit tests for `Executor`, `UnitOfWork`, `ScopedContextTrait`, and `DidPostgresRepo` over SQLite in-memory.

use std::sync::{Arc, Mutex};

use sea_orm::{ConnectionTrait, Database, DatabaseConnection, Statement};
use ymir_core::errors::Errors;

use super::{
    JoinedUnitOfWorkFactory, ScopedContextTrait, SeaOrmUnitOfWorkFactory, UnitOfWork,
    UnitOfWorkFactoryTrait,
};

async fn sqlite_mem() -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    db.execute_unprepared("CREATE TABLE t (id INTEGER PRIMARY KEY)")
        .await
        .unwrap();
    db
}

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
    let db = sqlite_mem().await;
    let backend = db.get_database_backend();

    let factory = SeaOrmUnitOfWorkFactory::new(db.clone());
    let owner = factory.begin().await.unwrap();
    assert!(owner.executor().is_some());

    let log = Arc::new(Mutex::new(Vec::new()));
    let l_owner = log.clone();
    owner.on_commit(move || l_owner.lock().unwrap().push("owner"));

    {
        let joined_factory = JoinedUnitOfWorkFactory::new(&owner);
        let joined = joined_factory.begin().await.unwrap();
        let exec = joined.executor().unwrap();
        exec.execute(Statement::from_string(backend, "INSERT INTO t VALUES (1)"))
            .await
            .unwrap();
        let l_joined = log.clone();
        joined.on_commit(move || l_joined.lock().unwrap().push("joined"));
        joined.commit().await.unwrap();
        assert!(log.lock().unwrap().is_empty());
    }

    owner.commit().await.unwrap();
    assert_eq!(*log.lock().unwrap(), vec!["owner", "joined"]);
    let rows = db
        .query_all(Statement::from_string(backend, "SELECT id FROM t"))
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
}

/// Any failed SQL statement inside `Executor::Tx` poisons the transaction so `commit` rejects and rolls back.
#[tokio::test]
async fn failed_sql_statement_poisons_transaction_and_blocks_commit() {
    let db = sqlite_mem().await;
    let backend = db.get_database_backend();

    let uow = UnitOfWork::begin(&db).await.unwrap();
    let fired = Arc::new(Mutex::new(false));
    let f = fired.clone();
    uow.on_commit(move || *f.lock().unwrap() = true);

    {
        let exec = uow.executor().unwrap();
        exec.execute(Statement::from_string(backend, "INSERT INTO t VALUES (1)"))
            .await
            .unwrap();
        // Duplicate primary key fails and poisons `Executor::Tx`, even if swallowed with `let _ =`.
        let _ = exec
            .execute(Statement::from_string(backend, "INSERT INTO t VALUES (1)"))
            .await;
        assert!(exec.is_failed());
    }

    let err = uow
        .commit()
        .await
        .expect_err("poisoned tx must fail commit");
    assert!(matches!(err, Errors::DatabaseError { .. }));
    assert!(!*fired.lock().unwrap());

    // First insert was rolled back when `commit` rejected the poisoned transaction.
    let rows = db
        .query_all(Statement::from_string(backend, "SELECT id FROM t"))
        .await
        .unwrap();
    assert!(rows.is_empty());
}

/// Holding an `Executor` clone past `commit` fails loudly instead of silently losing commit control.
#[tokio::test]
async fn leaked_executor_reference_causes_commit_to_fail_cleanly() {
    let db = sqlite_mem().await;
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
    let db = sqlite_mem().await;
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
    use sea_orm::EntityTrait;
    use sea_orm_migration::{MigrationTrait, MigratorTrait};

    use crate::entities::wallet::did;
    use crate::migrations::wallet::m20260622_120030_did;
    use crate::repo::postgres::IntoOverwriteActive;
    use crate::repo::postgres::wallet::DidPostgresRepo;
    use crate::repo::traits::wallet::DidRepoTrait;

    struct DidMigrator;
    impl MigratorTrait for DidMigrator {
        fn migrations() -> Vec<Box<dyn MigrationTrait>> {
            vec![Box::new(m20260622_120030_did::Migration)]
        }
    }

    let db = Database::connect("sqlite::memory:").await.unwrap();
    DidMigrator::up(&db, None).await.unwrap();

    let key_ref = ymir_crypto::keys::KeyRef::new("key-1", "key-1");
    let doc: ymir_crypto::dids::DidDocument = serde_json::from_value(serde_json::json!({
        "@context": ["https://www.w3.org/ns/did/v1"],
        "id": "did:web:alice",
        "verificationMethod": []
    }))
    .unwrap();
    let seed = did::Model {
        id: "did-row-1".to_string(),
        did: "did:web:alice".to_string(),
        alias: "alice".to_string(),
        r#default: true,
        r#type: ymir_crypto::dids::DidType::Web,
        keys: vec![key_ref.clone()],
        default_key: key_ref,
        did_document: doc,
        service: None,
    };
    did::Entity::insert(seed.into_active())
        .exec(&db)
        .await
        .unwrap();

    let repo = DidPostgresRepo::new(db);
    let err = repo.set_default_id("non-existent-did").await.unwrap_err();
    assert_eq!(err.info().status_code, 404);

    let default_did = repo.get_default().await.unwrap();
    assert_eq!(default_did.id, "did-row-1");
}
