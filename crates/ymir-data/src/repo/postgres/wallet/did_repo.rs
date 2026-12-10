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

use crate::entities::wallet::did;
use crate::repo::postgres::{BasicPostgresRepo, IntoOverwriteActive};
use crate::repo::traits::wallet::DidRepoTrait;
use async_trait::async_trait;
use sea_orm::prelude::Expr;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, TransactionTrait,
};
use ymir_core::errors::{Errors, Outcome};

pub struct DidPostgresRepo {
    db: DatabaseConnection,
}

impl DidPostgresRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn promote_to_default(&self, mut target: did::Model) -> Outcome<did::Model> {
        let txn = self.db.begin().await.map_err(|e| {
            Errors::db("Unable to begin DID default transaction", Some(Box::new(e)))
        })?;

        did::Entity::update_many()
            .col_expr(did::Column::Default, Expr::value(false))
            .filter(did::Column::Default.eq(true))
            .filter(did::Column::Id.ne(&target.id))
            .exec(&txn)
            .await
            .map_err(|e| Errors::db("Unable to clear previous default DID", Some(Box::new(e))))?;

        target.default = true;
        let updated = target
            .into_active()
            .update(&txn)
            .await
            .map_err(|e| Errors::db("Unable to set new default DID", Some(Box::new(e))))?;

        txn.commit().await.map_err(|e| {
            Errors::db(
                "Unable to commit default DID transaction",
                Some(Box::new(e)),
            )
        })?;
        Ok(updated)
    }
}

#[async_trait]
impl BasicPostgresRepo for DidPostgresRepo {
    type Entity = did::Entity;
    type Plan = did::Model;

    fn db(&self) -> &DatabaseConnection {
        &self.db
    }
}

#[async_trait]
impl DidRepoTrait for DidPostgresRepo {
    async fn get_by_did(&self, did: &str) -> Outcome<did::Model> {
        let query = did::Entity::find().filter(did::Column::Did.eq(did));
        self.basic_filter(query, "did", did).await
    }

    async fn get_default(&self) -> Outcome<did::Model> {
        let query = did::Entity::find().filter(did::Column::Default.eq(true));
        self.basic_filter(query, "default", "true").await
    }

    async fn set_default_id(&self, id: &str) -> Outcome<did::Model> {
        let target = self.basic_get_by_id(id).await?;
        self.promote_to_default(target).await
    }

    async fn set_default_by_did(&self, did: &str) -> Outcome<did::Model> {
        let target = self.get_by_did(did).await?;
        self.promote_to_default(target).await
    }

    async fn delete_by_did(&self, did: &str) -> Outcome<()> {
        let model = self.get_by_did(did).await?;
        self.basic_delete(&model.id).await
    }
}
