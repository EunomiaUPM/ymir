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

#![cfg(all(feature = "sea-orm", feature = "shared"))]

//! The pre-authorized code and the token of an issuance, over SQLite in memory.

use chrono::{Duration, Utc};
use sea_orm::{ConnectOptions, Database};
use sea_orm_migration::{MigrationTrait, MigratorTrait};
use ymir_core::types::access::RolePath;
use ymir_data::migrations::shared;
use ymir_data::repo::sea_orm::SeaOrmRepo;
use ymir_data::repo::traits::CrudRepoTrait;
use ymir_data::repo::traits::shared::IssuanceRepoTrait;
use ymir_oid4vc::entities::issuance::{Entity, Plan};
use ymir_oid4vc::issuance::BuildCtx;

struct Migrator;

impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        shared::issuance()
    }
}

#[tokio::test]
async fn a_code_is_spent_once_and_its_token_expires() {
    let mut options = ConnectOptions::new("sqlite::memory:");
    options.max_connections(1);
    let db = Database::connect(options).await.unwrap();
    Migrator::up(&db, None).await.unwrap();
    let repo = SeaOrmRepo::<Entity>::new(db);
    let plan = Plan {
        role: RolePath::root(),
        id: "i1".to_string(),
        subject_name: "ana".to_string(),
        vc_type_config: Vec::new(),
        aud: "http://issuer".to_string(),
        issuer_did: "did:example:issuer".to_string(),
        build_ctx: BuildCtx::base("ana", None),
    };
    let now = Utc::now();
    let created = repo.create(plan).await.unwrap();
    assert!(!created.token_expired(now));

    assert!(repo.spend_code("i1", now).await.unwrap());
    assert!(!repo.spend_code("i1", now).await.unwrap());
    assert!(!repo.spend_code("another", now).await.unwrap());

    let spent = repo.get_by_token(&created.token).await.unwrap();
    assert!(!spent.token_expired(now + Duration::seconds(599)));
    assert!(spent.token_expired(now + Duration::seconds(600)));
}
