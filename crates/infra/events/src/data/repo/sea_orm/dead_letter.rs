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

//! Dead letter repository.

use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryTrait,
};
use ymir_core::errors::{Errors, Outcome};
use ymir_data::paginated_spec::{Page, Sort};
use ymir_data::repo::sea_orm::OwnerScopeExt;
use ymir_oauth::OwnerScope;

use crate::data::repo::sea_orm::listing::NaiveKeyset;
use crate::data::repo::sea_orm::orm::dead_letter;
use crate::data::repo::traits::EventDeadLetterRepoTrait;
use crate::entities::DeadLetterFilter;
use crate::entities::DeadLetterRecord;
use crate::entities::DeadLetterStatus;

#[derive(Clone)]
pub struct SeaOrmDeadLetterRepo {
    db: DatabaseConnection,
}

impl SeaOrmDeadLetterRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl EventDeadLetterRepoTrait for SeaOrmDeadLetterRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_dead_letter(&self, record: &DeadLetterRecord) -> Outcome<DeadLetterRecord> {
        let active = dead_letter::ActiveModel::from_domain(record);
        dead_letter::Entity::insert(active)
            .exec_without_returning(&self.db)
            .await
            .map_err(|e| Errors::db("failed to create dead letter").with_source(e))?;
        Ok(record.clone())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_dead_letter(
        &self,
        scope: &OwnerScope,
        id: &str,
    ) -> Outcome<Option<DeadLetterRecord>> {
        let model = dead_letter::Entity::find()
            .filter(dead_letter::Column::Id.eq(id))
            .filter(scope.condition(
                dead_letter::Column::UserId,
                dead_letter::Column::UserRole,
                dead_letter::Column::Visibility,
            ))
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to query dead letter").with_source(e))?;

        match model {
            Some(m) => Ok(Some(m.into_domain()?)),
            None => Ok(None),
        }
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn list_dead_letters(
        &self,
        scope: &OwnerScope,
        filter: &DeadLetterFilter,
        page: &Page,
        sort: &Sort,
    ) -> Outcome<(Vec<DeadLetterRecord>, u64)> {
        let query = dead_letter::Entity::find()
            .filter(scope.condition(
                dead_letter::Column::UserId,
                dead_letter::Column::UserRole,
                dead_letter::Column::Visibility,
            ))
            .apply_if(filter.status.clone(), |q, s| {
                q.filter(dead_letter::Column::Status.eq(s))
            });

        let total = query
            .clone()
            .count(&self.db)
            .await
            .map_err(|e| Errors::db("failed to count dead letters").with_source(e))?;
        let models = NaiveKeyset::apply(
            query,
            page,
            sort,
            dead_letter::Column::FailedAt,
            dead_letter::Column::Id,
        )
        .all(&self.db)
        .await
        .map_err(|e| Errors::db("failed to list dead letters").with_source(e))?;

        let list = models
            .into_iter()
            .map(dead_letter::Model::into_domain)
            .collect::<Outcome<Vec<_>>>()?;
        Ok((list, total))
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn mark_replayed(&self, id: &str) -> Outcome<()> {
        if let Some(model) = dead_letter::Entity::find()
            .filter(dead_letter::Column::Id.eq(id))
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to find dead letter").with_source(e))?
        {
            let mut active: dead_letter::ActiveModel = model.into();
            active.status = ActiveValue::Set(DeadLetterStatus::Replayed.as_str().to_string());
            active.replayed_at = ActiveValue::Set(Some(Utc::now().naive_utc()));
            active
                .update(&self.db)
                .await
                .map_err(|e| Errors::db("failed to update dead letter").with_source(e))?;
        }
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn delete_dead_letter(&self, scope: &OwnerScope, id: &str) -> Outcome<()> {
        dead_letter::Entity::delete_many()
            .filter(dead_letter::Column::Id.eq(id))
            .filter(scope.condition(
                dead_letter::Column::UserId,
                dead_letter::Column::UserRole,
                dead_letter::Column::Visibility,
            ))
            .exec(&self.db)
            .await
            .map_err(|e| Errors::db("failed to delete dead letter").with_source(e))?;
        Ok(())
    }
}
