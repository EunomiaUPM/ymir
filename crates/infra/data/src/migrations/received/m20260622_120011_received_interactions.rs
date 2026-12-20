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
                    .table(ReceivedInteractions::Table)
                    .col(
                        ColumnDef::new(ReceivedInteractions::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::GrantId)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::Start)
                            .json_binary()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::Method)
                            .string_len(32)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::CallbackUri)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::KeySource)
                            .json_binary()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::ClientNonce)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::HashMethod)
                            .string_len(32)
                            .not_null(),
                    )
                    .col(ColumnDef::new(ReceivedInteractions::Hints).json_binary())
                    .col(
                        ColumnDef::new(ReceivedInteractions::ContinuationEndpoint)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::ContinuationId)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::ContinuationToken)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(ReceivedInteractions::ContinuationWait).big_integer())
                    .col(
                        ColumnDef::new(ReceivedInteractions::AsNonce)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::InteractRef)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::Hash)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedInteractions::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name("idx_received_interactions_grant_id")
                    .table(ReceivedInteractions::Table)
                    .col(ReceivedInteractions::GrantId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(ReceivedInteractions::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum ReceivedInteractions {
    #[iden = "received_interactions"]
    Table,
    Id,
    GrantId,
    Start,
    Method,
    CallbackUri,
    KeySource,
    ClientNonce,
    HashMethod,
    Hints,
    ContinuationEndpoint,
    ContinuationId,
    ContinuationToken,
    ContinuationWait,
    AsNonce,
    InteractRef,
    Hash,
    CreatedAt,
}
