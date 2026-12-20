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
                    .table(ReceivedVerifications::Table)
                    .col(
                        ColumnDef::new(ReceivedVerifications::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(ReceivedVerifications::GrantId)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedVerifications::State)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedVerifications::Nonce)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedVerifications::VcType)
                            .json_binary()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedVerifications::Audience)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(ReceivedVerifications::Holder).string())
                    .col(ColumnDef::new(ReceivedVerifications::Vpt).string())
                    .col(
                        ColumnDef::new(ReceivedVerifications::Vcs)
                            .array(ColumnType::String(StringLen::None))
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedVerifications::Status)
                            .string_len(32)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ReceivedVerifications::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(ReceivedVerifications::EndedAt).timestamp_with_time_zone())
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name("idx_received_verifications_grant_id")
                    .table(ReceivedVerifications::Table)
                    .col(ReceivedVerifications::GrantId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(ReceivedVerifications::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum ReceivedVerifications {
    #[iden = "received_verifications"]
    Table,
    Id,
    GrantId,
    State,
    Nonce,
    VcType,
    Audience,
    Holder,
    Vpt,
    Vcs,
    Status,
    CreatedAt,
    EndedAt,
}
