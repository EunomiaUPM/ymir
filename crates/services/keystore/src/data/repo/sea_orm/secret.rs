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

//! The metadata of the secrets in the `keystore_secrets` table; their values are in the vault.

use chrono::Utc;
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, Select};
use ymir_core::errors::{Errors, Outcome};
use ymir_data::repo::sea_orm::Like;

use super::create_error;
use crate::data::repo::sea_orm::orm::secret;
use crate::data::repo::traits::SecretMetadataRepoTrait;
use crate::entities::{Key, Metadata, PrefixFilter, Version};
use crate::errors::{EntryKind, KeystoreErrors};

pub struct SeaOrmSecretRepo {
    db: DatabaseConnection,
}

impl SeaOrmSecretRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// The live rows of `filter`: of its user, under its prefix.
    fn filtered(filter: &PrefixFilter) -> Select<secret::Entity> {
        let mut query = secret::Entity::find().filter(secret::Column::DeletedAt.is_null());
        if let Some(user_id) = &filter.user_id {
            query = query.filter(secret::Column::UserId.eq(user_id));
        }
        if let Some(prefix) = filter.prefix.as_deref().filter(|p| !p.is_empty()) {
            query = query.filter(secret::Column::Key.like(Like::starts_with(prefix)));
        }
        query
    }

    fn metadata(rows: Vec<secret::Model>) -> Outcome<Vec<Metadata>> {
        rows.into_iter().map(secret::Model::into_metadata).collect()
    }
}

fn db_error(what: &'static str) -> impl FnOnce(sea_orm::DbErr) -> Errors {
    move |e| Errors::db(what).with_source(e)
}

#[async_trait::async_trait]
impl SecretMetadataRepoTrait for SeaOrmSecretRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_all(&self, filter: &PrefixFilter) -> Outcome<Vec<Metadata>> {
        let rows = Self::filtered(filter)
            .all(&self.db)
            .await
            .map_err(db_error("Error reading secrets"))?;
        Self::metadata(rows)
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn count(&self, filter: &PrefixFilter) -> Outcome<u64> {
        Self::filtered(filter)
            .count(&self.db)
            .await
            .map_err(db_error("Error counting secrets"))
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_batch(&self, user_id: &str, keys: &[Key]) -> Outcome<Vec<Metadata>> {
        let rows = secret::Entity::find()
            .filter(secret::Column::UserId.eq(user_id))
            .filter(secret::Column::Key.is_in(keys.iter().map(Key::as_str)))
            .filter(secret::Column::DeletedAt.is_null())
            .all(&self.db)
            .await
            .map_err(db_error("Error reading secrets"))?;
        Self::metadata(rows)
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_by_key(&self, user_id: &str, key: &Key) -> Outcome<Option<Metadata>> {
        let row = secret::Entity::find_by_id((user_id.to_string(), key.as_str().to_string()))
            .filter(secret::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(db_error("Error reading a secret"))?;
        row.map(secret::Model::into_metadata).transpose()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create(
        &self,
        user_id: &str,
        key: &Key,
        description: Option<String>,
    ) -> Outcome<Metadata> {
        if self.get_by_key(user_id, key).await?.is_some() {
            return Err(Errors::entry_already_exists(EntryKind::Secret, key));
        }
        let model =
            secret::Entity::insert(secret::ActiveModel::new_secret(user_id, key, description))
                .exec_with_returning(&self.db)
                .await
                .map_err(create_error(
                    EntryKind::Secret,
                    key,
                    "Error creating a secret",
                ))?;
        model.into_metadata()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn update(
        &self,
        user_id: &str,
        key: &Key,
        expected: Version,
        description: Option<String>,
    ) -> Outcome<Metadata> {
        let mut update = secret::Entity::update_many()
            .col_expr(
                secret::Column::Version,
                Expr::value(expected.next().value() as i64),
            )
            .col_expr(
                secret::Column::UpdatedAt,
                Expr::value(Utc::now().fixed_offset()),
            )
            .col_expr(secret::Column::UpdatedBy, Expr::value(user_id.to_string()));
        if let Some(description) = description {
            update = update.col_expr(secret::Column::Description, Expr::value(description));
        }
        // Only over the version the caller read: two edits of the same version cannot both win.
        let changed = update
            .filter(secret::Column::UserId.eq(user_id))
            .filter(secret::Column::Key.eq(key.as_str()))
            .filter(secret::Column::Version.eq(expected.value() as i64))
            .filter(secret::Column::DeletedAt.is_null())
            .exec(&self.db)
            .await
            .map_err(db_error("Error updating a secret"))?
            .rows_affected;
        match self.get_by_key(user_id, key).await? {
            Some(metadata) if changed > 0 => Ok(metadata),
            Some(metadata) => Err(Errors::entry_version_conflict(
                EntryKind::Secret,
                key,
                expected,
                metadata.version,
            )),
            None => Err(Errors::entry_not_found(EntryKind::Secret, key)),
        }
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn delete(&self, user_id: &str, key: &Key) -> Outcome<()> {
        let deleted = secret::Entity::delete_by_id((user_id.to_string(), key.as_str().to_string()))
            .exec(&self.db)
            .await
            .map_err(db_error("Error deleting a secret"))?
            .rows_affected;
        if deleted == 0 {
            return Err(Errors::entry_not_found(EntryKind::Secret, key));
        }
        Ok(())
    }
}
