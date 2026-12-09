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

use chrono::Utc;
use sea_orm::prelude::{DateTimeWithTimeZone, Expr};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, SqlErr};
use ymir_core::errors::{Outcome, RepoIntoErrors};

use crate::data::repo::secrets::{SecretRepoErrors, SecretRepoTrait};
use crate::data::sea_orm::orm::secret;
use crate::entities::commands::{EditSecretCommand, NewSecretCommand};
use crate::entities::entry::SecretEntry;
use crate::entities::filters::PrefixFilter;
use crate::entities::key::Key;

pub struct SeaOrmSecretRepo {
    db: DatabaseConnection,
}

impl SeaOrmSecretRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait::async_trait]
impl SecretRepoTrait for SeaOrmSecretRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_all_secrets(&self, filter: &PrefixFilter) -> Outcome<Vec<SecretEntry>> {
        let mut query = secret::Entity::find().filter(secret::Column::DeletedAt.is_null());
        if let Some(user_id) = &filter.user_id {
            query = query.filter(secret::Column::UserId.eq(user_id));
        }
        if let Some(prefix) = &filter.prefix {
            if !prefix.is_empty() {
                query = query.filter(secret::Column::Key.like(format!("{prefix}%")));
            }
        }
        let rows = query
            .all(&self.db)
            .await
            .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())?;

        rows.into_iter()
            .map(|m| {
                m.into_entry()
                    .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())
            })
            .collect()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn count_secrets(&self, filter: &PrefixFilter) -> Outcome<u64> {
        use sea_orm::PaginatorTrait;
        let mut query = secret::Entity::find().filter(secret::Column::DeletedAt.is_null());
        if let Some(user_id) = &filter.user_id {
            query = query.filter(secret::Column::UserId.eq(user_id));
        }
        if let Some(prefix) = &filter.prefix {
            if !prefix.is_empty() {
                query = query.filter(secret::Column::Key.like(format!("{prefix}%")));
            }
        }
        query
            .count(&self.db)
            .await
            .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_batch_secrets(&self, user_id: &str, keys: &[Key]) -> Outcome<Vec<SecretEntry>> {
        let key_strs: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
        let rows = secret::Entity::find()
            .filter(secret::Column::UserId.eq(user_id))
            .filter(secret::Column::Key.is_in(key_strs))
            .filter(secret::Column::DeletedAt.is_null())
            .all(&self.db)
            .await
            .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())?;

        rows.into_iter()
            .map(|m| {
                m.into_entry()
                    .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())
            })
            .collect()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_secret_by_key(&self, user_id: &str, key: &Key) -> Outcome<Option<SecretEntry>> {
        let row = secret::Entity::find_by_id((user_id.to_string(), key.as_str().to_string()))
            .filter(secret::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())?;

        row.map(|m| {
            m.into_entry()
                .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())
        })
        .transpose()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_secret(&self, user_id: &str, cmd: &NewSecretCommand) -> Outcome<SecretEntry> {
        let exists =
            secret::Entity::find_by_id((user_id.to_string(), cmd.key.as_str().to_string()))
                .filter(secret::Column::DeletedAt.is_null())
                .one(&self.db)
                .await
                .map_err(|e| SecretRepoErrors::ErrorCreatingSecret(e.into()).into_errors())?
                .is_some();

        if exists {
            return Err(SecretRepoErrors::SecretAlreadyExists.into_errors());
        }

        let active = secret::ActiveModel::from_new_cmd(user_id, cmd);
        let model = secret::Entity::insert(active)
            .exec_with_returning(&self.db)
            .await
            .map_err(|e| match e.sql_err() {
                Some(SqlErr::UniqueConstraintViolation(_)) => {
                    SecretRepoErrors::SecretAlreadyExists.into_errors()
                }
                _ => SecretRepoErrors::ErrorCreatingSecret(e.into()).into_errors(),
            })?;

        model
            .into_entry()
            .map_err(|e| SecretRepoErrors::ErrorCreatingSecret(e.into()).into_errors())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn put_secret(
        &self,
        user_id: &str,
        key: &Key,
        cmd: &EditSecretCommand,
    ) -> Outcome<SecretEntry> {
        use crate::entities::version::Version;

        let expected = cmd.expected_version.value() as i64;
        let now: DateTimeWithTimeZone = Utc::now().into();

        let mut update = secret::Entity::update_many()
            .col_expr(
                secret::Column::Value,
                Expr::value(cmd.value.expose().clone()),
            )
            .col_expr(secret::Column::Version, Expr::value(expected + 1))
            .col_expr(secret::Column::UpdatedAt, Expr::value(now))
            .col_expr(secret::Column::UpdatedBy, Expr::value(String::new()));
        if let Some(desc) = &cmd.description {
            update = update.col_expr(secret::Column::Description, Expr::value(Some(desc.clone())));
        }

        let res = update
            .filter(secret::Column::UserId.eq(user_id))
            .filter(secret::Column::Key.eq(key.as_str()))
            .filter(secret::Column::DeletedAt.is_null())
            .filter(secret::Column::Version.eq(expected))
            .exec(&self.db)
            .await
            .map_err(|e| SecretRepoErrors::ErrorUpdatingSecret(e.into()).into_errors())?;

        if res.rows_affected == 0 {
            let current =
                secret::Entity::find_by_id((user_id.to_string(), key.as_str().to_string()))
                    .filter(secret::Column::DeletedAt.is_null())
                    .one(&self.db)
                    .await
                    .map_err(|e| SecretRepoErrors::ErrorFetchingSecret(e.into()).into_errors())?;
            return match current {
                None => Err(SecretRepoErrors::SecretNotFound.into_errors()),
                Some(actual) => Err(SecretRepoErrors::VersionConflict {
                    expected: cmd.expected_version,
                    actual: Version::new(actual.version as u64),
                }
                .into_errors()),
            };
        }

        let updated = secret::Entity::find_by_id((user_id.to_string(), key.as_str().to_string()))
            .filter(secret::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(|e| SecretRepoErrors::ErrorUpdatingSecret(e.into()).into_errors())?
            .ok_or_else(|| SecretRepoErrors::SecretNotFound.into_errors())?;

        updated
            .into_entry()
            .map_err(|e| SecretRepoErrors::ErrorUpdatingSecret(e.into()).into_errors())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn delete_secret(&self, user_id: &str, key: &Key) -> Outcome<()> {
        let result =
            secret::Entity::delete_by_id((user_id.to_string(), key.as_str().to_string()))
                .exec(&self.db)
                .await
                .map_err(|e| SecretRepoErrors::ErrorDeletingSecret(e.into()).into_errors())?;

        if result.rows_affected == 0 {
            return Err(SecretRepoErrors::SecretNotFound.into_errors());
        }
        Ok(())
    }
}
