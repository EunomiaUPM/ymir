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

//! Parameters in the `keystore_parameters` table.

use chrono::Utc;
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, Select};
use serde_json::Value;
use ymir_core::errors::{Errors, Outcome};
use ymir_data::repo::sea_orm::Like;

use super::create_error;
use crate::data::repo::sea_orm::orm::parameter;
use crate::data::repo::traits::ParameterRepoTrait;
use crate::entities::{EditParameterCommand, Entry, Key, NewParameterCommand, PrefixFilter};
use crate::errors::{EntryKind, KeystoreErrors};

pub struct SeaOrmParameterRepo {
    db: DatabaseConnection,
}

impl SeaOrmParameterRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// The live rows of `filter`: of its user, under its prefix.
    fn filtered(filter: &PrefixFilter) -> Select<parameter::Entity> {
        let mut query = parameter::Entity::find().filter(parameter::Column::DeletedAt.is_null());
        if let Some(user_id) = &filter.user_id {
            query = query.filter(parameter::Column::UserId.eq(user_id));
        }
        if let Some(prefix) = filter.prefix.as_deref().filter(|p| !p.is_empty()) {
            query = query.filter(parameter::Column::Key.like(Like::starts_with(prefix)));
        }
        query
    }

    fn by_key(user_id: &str, key: &Key) -> Select<parameter::Entity> {
        parameter::Entity::find_by_id((user_id.to_string(), key.as_str().to_string()))
            .filter(parameter::Column::DeletedAt.is_null())
    }

    fn entries(rows: Vec<parameter::Model>) -> Outcome<Vec<Entry<Value>>> {
        rows.into_iter().map(parameter::Model::into_entry).collect()
    }
}

fn db_error(what: &'static str) -> impl FnOnce(sea_orm::DbErr) -> Errors {
    move |e| Errors::db(what).with_source(e)
}

#[async_trait::async_trait]
impl ParameterRepoTrait for SeaOrmParameterRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_all_parameters(&self, filter: &PrefixFilter) -> Outcome<Vec<Entry<Value>>> {
        let rows = Self::filtered(filter)
            .all(&self.db)
            .await
            .map_err(db_error("Error reading parameters"))?;
        Self::entries(rows)
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn count_parameters(&self, filter: &PrefixFilter) -> Outcome<u64> {
        Self::filtered(filter)
            .count(&self.db)
            .await
            .map_err(db_error("Error counting parameters"))
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_batch_parameters(
        &self,
        user_id: &str,
        keys: &[Key],
    ) -> Outcome<Vec<Entry<Value>>> {
        let rows = parameter::Entity::find()
            .filter(parameter::Column::UserId.eq(user_id))
            .filter(parameter::Column::Key.is_in(keys.iter().map(Key::as_str)))
            .filter(parameter::Column::DeletedAt.is_null())
            .all(&self.db)
            .await
            .map_err(db_error("Error reading parameters"))?;
        Self::entries(rows)
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_parameter_by_key(
        &self,
        user_id: &str,
        key: &Key,
    ) -> Outcome<Option<Entry<Value>>> {
        let row = Self::by_key(user_id, key)
            .one(&self.db)
            .await
            .map_err(db_error("Error reading a parameter"))?;
        row.map(parameter::Model::into_entry).transpose()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_parameter(
        &self,
        user_id: &str,
        cmd: &NewParameterCommand<Value>,
    ) -> Outcome<Entry<Value>> {
        if self
            .get_parameter_by_key(user_id, &cmd.key)
            .await?
            .is_some()
        {
            return Err(Errors::entry_already_exists(EntryKind::Parameter, &cmd.key));
        }
        let model = parameter::Entity::insert(parameter::ActiveModel::from_new_cmd(user_id, cmd))
            .exec_with_returning(&self.db)
            .await
            .map_err(create_error(
                EntryKind::Parameter,
                &cmd.key,
                "Error creating a parameter",
            ))?;
        model.into_entry()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn put_parameter(
        &self,
        user_id: &str,
        key: &Key,
        cmd: &EditParameterCommand<Value>,
        actor: &str,
    ) -> Outcome<Entry<Value>> {
        let mut update = parameter::Entity::update_many()
            .col_expr(parameter::Column::Value, Expr::value(cmd.value.clone()))
            .col_expr(
                parameter::Column::Version,
                Expr::value(cmd.expected_version.next().value() as i64),
            )
            .col_expr(
                parameter::Column::UpdatedAt,
                Expr::value(Utc::now().fixed_offset()),
            )
            .col_expr(parameter::Column::UpdatedBy, Expr::value(actor.to_string()));
        if let Some(description) = &cmd.description {
            update = update.col_expr(
                parameter::Column::Description,
                Expr::value(description.clone()),
            );
        }
        // Only over the version the caller read: two edits of the same version cannot both win.
        let changed = update
            .filter(parameter::Column::UserId.eq(user_id))
            .filter(parameter::Column::Key.eq(key.as_str()))
            .filter(parameter::Column::Version.eq(cmd.expected_version.value() as i64))
            .filter(parameter::Column::DeletedAt.is_null())
            .exec(&self.db)
            .await
            .map_err(db_error("Error updating a parameter"))?
            .rows_affected;
        let current = self.get_parameter_by_key(user_id, key).await?;
        match current {
            Some(entry) if changed > 0 => Ok(entry),
            Some(entry) => Err(Errors::entry_version_conflict(
                EntryKind::Parameter,
                key,
                cmd.expected_version,
                entry.metadata.version,
            )),
            None => Err(Errors::entry_not_found(EntryKind::Parameter, key)),
        }
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn delete_parameter(&self, user_id: &str, key: &Key) -> Outcome<()> {
        let deleted =
            parameter::Entity::delete_by_id((user_id.to_string(), key.as_str().to_string()))
                .exec(&self.db)
                .await
                .map_err(db_error("Error deleting a parameter"))?
                .rows_affected;
        if deleted == 0 {
            return Err(Errors::entry_not_found(EntryKind::Parameter, key));
        }
        Ok(())
    }
}
