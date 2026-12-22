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
                    .table(ReceivedGrants::Table)
                    .col(
                        ColumnDef::new(ReceivedGrants::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(ReceivedGrants::Role).string().not_null())
                    .col(
                        ColumnDef::new(ReceivedGrants::Visibility)
                            .string_len(16)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedGrants::ParticipantNick)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedGrants::ExtraFields)
                            .json_binary()
                            .not_null(),
                    )
                    .col(ColumnDef::new(ReceivedGrants::ParticipantId).string())
                    .col(ColumnDef::new(ReceivedGrants::Kind).string().not_null())
                    .col(
                        ColumnDef::new(ReceivedGrants::FinalTokenHash)
                            .string()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(ReceivedGrants::FinalExpiresAt).timestamp_with_time_zone())
                    .col(
                        ColumnDef::new(ReceivedGrants::ManagingId)
                            .string()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(ReceivedGrants::ManagingTokenHash).string())
                    .col(
                        ColumnDef::new(ReceivedGrants::ManagingExpiresAt)
                            .timestamp_with_time_zone(),
                    )
                    .col(ColumnDef::new(ReceivedGrants::VcTypeConfig).json_binary())
                    .col(ColumnDef::new(ReceivedGrants::Status).string().not_null())
                    .col(
                        ColumnDef::new(ReceivedGrants::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(ReceivedGrants::EndedAt).timestamp_with_time_zone())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(ReceivedGrants::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum ReceivedGrants {
    #[iden = "received_grants"]
    Table,
    Id,
    Role,
    Visibility,
    ParticipantNick,
    ExtraFields,
    ParticipantId,
    Kind,
    FinalTokenHash,
    FinalExpiresAt,
    ManagingId,
    ManagingTokenHash,
    ManagingExpiresAt,
    VcTypeConfig,
    Status,
    CreatedAt,
    EndedAt,
}
