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

use sea_orm_migration::prelude::*;

/// `issuance` → `issuances`, without `nonce`: the proof's nonce comes from the Nonce Endpoint
/// (OpenID4VCI 1.0 §7), not from the issuance.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let rename = Table::rename()
            .table(Alias::new("issuance"), Issuances::Table)
            .to_owned();
        manager.rename_table(rename).await?;
        let drop = Table::alter()
            .table(Issuances::Table)
            .drop_column(Issuances::Nonce)
            .to_owned();
        manager.alter_table(drop).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let add = Table::alter()
            .table(Issuances::Table)
            .add_column(
                ColumnDef::new(Issuances::Nonce)
                    .string()
                    .not_null()
                    .default(""),
            )
            .to_owned();
        manager.alter_table(add).await?;
        let rename = Table::rename()
            .table(Issuances::Table, Alias::new("issuance"))
            .to_owned();
        manager.rename_table(rename).await
    }
}

#[derive(DeriveIden)]
enum Issuances {
    Table,
    Nonce,
}
