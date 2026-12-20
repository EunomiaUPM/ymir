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
                    .table(SentVerifications::Table)
                    .col(
                        ColumnDef::new(SentVerifications::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(SentVerifications::GrantId)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(SentVerifications::Uri).string().not_null())
                    .col(
                        ColumnDef::new(SentVerifications::Scheme)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SentVerifications::ResponseType)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SentVerifications::ClientId)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SentVerifications::ResponseMode)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SentVerifications::RequestUri)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SentVerifications::ClientIdPrefix)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(SentVerifications::Nonce).string().not_null())
                    .col(
                        ColumnDef::new(SentVerifications::ResponseUri)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(SentVerifications::Status)
                            .string_len(32)
                            .not_null(),
                    )
                    // Why it failed, as the wallet reported it.
                    .col(ColumnDef::new(SentVerifications::Reason).string())
                    .col(
                        ColumnDef::new(SentVerifications::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(SentVerifications::EndedAt).timestamp_with_time_zone())
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name("idx_sent_verifications_grant_id")
                    .table(SentVerifications::Table)
                    .col(SentVerifications::GrantId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SentVerifications::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum SentVerifications {
    #[iden = "sent_verifications"]
    Table,
    Id,
    GrantId,
    Uri,
    Scheme,
    ResponseType,
    ClientId,
    ResponseMode,
    RequestUri,
    ClientIdPrefix,
    Nonce,
    ResponseUri,
    Status,
    Reason,
    CreatedAt,
    EndedAt,
}
