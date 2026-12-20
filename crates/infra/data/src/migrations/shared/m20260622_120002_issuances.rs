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

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Issuances::Table)
                    .col(
                        ColumnDef::new(Issuances::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Issuances::Role).string().not_null())
                    .col(ColumnDef::new(Issuances::SubjectName).string().not_null())
                    .col(ColumnDef::new(Issuances::PreAuthCode).string().not_null())
                    .col(
                        ColumnDef::new(Issuances::VcTypeConfig)
                            .json_binary()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Issuances::Token).string().not_null())
                    .col(
                        ColumnDef::new(Issuances::TokenExpiration)
                            .big_integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Issuances::TokenIssuedAt).timestamp_with_time_zone())
                    .col(ColumnDef::new(Issuances::Aud).string().not_null())
                    .col(ColumnDef::new(Issuances::IssuerDid).string().not_null())
                    .col(ColumnDef::new(Issuances::CredentialId).string().not_null())
                    .col(ColumnDef::new(Issuances::Credential).string())
                    .col(ColumnDef::new(Issuances::BuildCtx).json_binary().not_null())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Issuances::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum Issuances {
    #[iden = "issuances"]
    Table,
    Id,
    Role,
    SubjectName,
    PreAuthCode,
    VcTypeConfig,
    Token,
    TokenExpiration,
    TokenIssuedAt,
    Aud,
    IssuerDid,
    CredentialId,
    Credential,
    BuildCtx,
}
