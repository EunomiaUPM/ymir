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

use crate::repo::sea_orm::SeaOrmRepo;
use crate::repo::traits::CrudRepoTrait;
use crate::repo::traits::wallet::DidRepoTrait;
use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, TransactionTrait};
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::entities::did;

#[async_trait]
impl DidRepoTrait for SeaOrmRepo<did::Entity> {
    async fn get_by_did(&self, did: &str) -> Outcome<did::Model> {
        let query = did::Entity::find().filter(did::Column::Did.eq(did));
        self.find_one(query, "did", did).await
    }

    async fn get_default(&self) -> Outcome<did::Model> {
        let query = did::Entity::find().filter(did::Column::Default.eq(true));
        self.find_one(query, "default", "true").await
    }

    async fn set_default_id(&self, id: &str) -> Outcome<did::Model> {
        let target = CrudRepoTrait::<did::Model, did::Model>::get_by_id(self, id).await?;
        make_default(self.db(), target).await
    }
    async fn set_default_by_did(&self, did: &str) -> Outcome<did::Model> {
        let target = self.get_by_did(did).await?;
        make_default(self.db(), target).await
    }
    async fn delete_by_did(&self, did: &str) -> Outcome<()> {
        let model = self.get_by_did(did).await?;
        CrudRepoTrait::<did::Model, did::Model>::delete(self, &model.id).await
    }
}

/// Makes `target` the only default DID, in one transaction.
async fn make_default(db: &DatabaseConnection, mut target: did::Model) -> Outcome<did::Model> {
    let txn = db
        .begin()
        .await
        .map_err(|e| Errors::db("Unable to begin the default DID transaction").with_source(e))?;
    did::Entity::update_many()
        .col_expr(did::Column::Default, Expr::value(false))
        .filter(did::Column::Default.eq(true))
        .filter(did::Column::Id.ne(target.id.as_str()))
        .exec(&txn)
        .await
        .map_err(|e| Errors::db("Unable to clear the previous default DID").with_source(e))?;
    did::Entity::update_many()
        .col_expr(did::Column::Default, Expr::value(true))
        .filter(did::Column::Id.eq(target.id.as_str()))
        .exec(&txn)
        .await
        .map_err(|e| Errors::db("Unable to set the new default DID").with_source(e))?;
    txn.commit()
        .await
        .map_err(|e| Errors::db("Unable to commit the default DID transaction").with_source(e))?;
    target.default = true;
    Ok(target)
}
