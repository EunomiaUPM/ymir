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

//! What is left to send to an external broker.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261113_0000006_event_outbox"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(EventOutbox::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(EventOutbox::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(EventOutbox::SinkName)
                            .string_len(32)
                            .not_null(),
                    )
                    .col(ColumnDef::new(EventOutbox::EventId).string().not_null())
                    .col(ColumnDef::new(EventOutbox::Destination).string().not_null())
                    .col(
                        ColumnDef::new(EventOutbox::PartitionKey)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(EventOutbox::EnvelopeJson).json().not_null())
                    .col(
                        ColumnDef::new(EventOutbox::Attempts)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(EventOutbox::NextRetryAt)
                            .date_time()
                            .not_null(),
                    )
                    .col(ColumnDef::new(EventOutbox::LastError).string().null())
                    .col(
                        ColumnDef::new(EventOutbox::Status)
                            .string_len(32)
                            .not_null()
                            .default("Pending"),
                    )
                    .col(
                        ColumnDef::new(EventOutbox::CreatedAt)
                            .date_time()
                            .not_null(),
                    )
                    .col(ColumnDef::new(EventOutbox::DeliveredAt).date_time().null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_event_outbox_due")
                    .table(EventOutbox::Table)
                    .col(EventOutbox::Status)
                    .col(EventOutbox::NextRetryAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(EventOutbox::Table).to_owned())
            .await
    }
}

/// Durable external broker outbox (`event_outbox`).
#[derive(DeriveIden)]
pub enum EventOutbox {
    Table,
    Id,
    SinkName,
    EventId,
    Destination,
    PartitionKey,
    EnvelopeJson,
    Attempts,
    NextRetryAt,
    LastError,
    Status,
    CreatedAt,
    DeliveredAt,
}
