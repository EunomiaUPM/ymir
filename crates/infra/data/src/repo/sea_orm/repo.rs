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

use std::marker::PhantomData;

use async_trait::async_trait;
use sea_orm::{
    ActiveModelBehavior, ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel,
    PrimaryKeyTrait, QuerySelect, Select,
};
use ymir_core::errors::{Errors, Outcome};

use crate::repo::traits::CrudRepoTrait;

/// The repository of the table `E` on sea-orm; each table adds its own queries in its file.
pub struct SeaOrmRepo<E> {
    db: DatabaseConnection,
    _entity: PhantomData<E>,
}

impl<E> SeaOrmRepo<E> {
    pub fn new(db: DatabaseConnection) -> Self {
        Self {
            db,
            _entity: PhantomData,
        }
    }

    pub fn db(&self) -> &DatabaseConnection {
        &self.db
    }
}

impl<E: EntityTrait> SeaOrmRepo<E> {
    /// The one row `select` finds; a missing-resource error naming `column` and `value` if none.
    pub async fn find_one(
        &self,
        select: Select<E>,
        column: &str,
        value: &str,
    ) -> Outcome<E::Model> {
        let reason = || format!("Unable to find model with column '{column}' with value {value}");
        select
            .one(self.db())
            .await
            .map_err(|e| Errors::db(reason()).with_source(e))?
            .ok_or_else(|| Errors::missing_resource(value, reason()))
    }
}

/// The row as an `ActiveModel` with every column set, so `update` writes them all.
pub(crate) fn overwrite<A: ActiveModelTrait>(model: impl IntoActiveModel<A>) -> A {
    model.into_active_model().reset_all()
}

/// The CRUD of every table with a `String` key, written once.
#[async_trait]
impl<E, P> CrudRepoTrait<E::Model, P> for SeaOrmRepo<E>
where
    E: EntityTrait + Send + Sync + 'static,
    E::Model: IntoActiveModel<E::ActiveModel> + Send + Sync + 'static,
    E::ActiveModel: ActiveModelTrait<Entity = E> + ActiveModelBehavior + Send + Sync + 'static,
    E::PrimaryKey: PrimaryKeyTrait<ValueType = String>,
    P: Into<E::Model> + Send + Sync + 'static,
{
    async fn get_all(&self, limit: Option<u64>, offset: Option<u64>) -> Outcome<Vec<E::Model>> {
        E::find()
            .limit(limit.unwrap_or(100_000))
            .offset(offset.unwrap_or(0))
            .all(self.db())
            .await
            .map_err(|e| Errors::db("Unable to get all models").with_source(e))
    }

    async fn get_by_id(&self, id: &str) -> Outcome<E::Model> {
        E::find_by_id(id.to_string())
            .one(self.db())
            .await
            .map_err(|e| Errors::db(format!("Unable to get model with id: {id}")).with_source(e))?
            .ok_or_else(|| Errors::missing_resource(id, format!("Model not found: {id}")))
    }

    async fn create(&self, plan: P) -> Outcome<E::Model> {
        overwrite(plan.into())
            .insert(self.db())
            .await
            .map_err(|e| Errors::db("Unable to create model").with_source(e))
    }

    async fn update(&self, model: E::Model) -> Outcome<E::Model> {
        overwrite(model)
            .update(self.db())
            .await
            .map_err(|e| Errors::db("Unable to update model").with_source(e))
    }

    async fn delete(&self, id: &str) -> Outcome<()> {
        E::delete_by_id(id.to_string())
            .exec(self.db())
            .await
            .map_err(|e| Errors::db(format!("delete {id} failed")).with_source(e))?;
        Ok(())
    }
}
