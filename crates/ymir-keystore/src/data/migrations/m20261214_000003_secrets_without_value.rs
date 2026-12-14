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

//! The secret values leave the database: they are always kept in the vault.

use sea_orm_migration::prelude::*;

use super::m20260519_000002_secrets::KeystoreSecrets;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261214_000003_keystore_secrets_without_value"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(KeystoreSecrets::Table)
                    .drop_column(KeystoreSecrets::Value)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // The values are not brought back: they stay in the vault.
        manager
            .alter_table(
                Table::alter()
                    .table(KeystoreSecrets::Table)
                    .add_column(ColumnDef::new(KeystoreSecrets::Value).json_binary().null())
                    .to_owned(),
            )
            .await
    }
}
