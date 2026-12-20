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

//! Deliveries given up.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20260601_0000004_dead_letter_queue"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(DeadLetterQueue::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(DeadLetterQueue::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(DeadLetterQueue::UserId).string().not_null())
                    .col(
                        ColumnDef::new(DeadLetterQueue::UserRole)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(DeadLetterQueue::Visibility)
                            .string_len(16)
                            .not_null(),
                    )
                    .col(ColumnDef::new(DeadLetterQueue::DeliveryId).string())
                    .col(ColumnDef::new(DeadLetterQueue::EventId).string().not_null())
                    .col(
                        ColumnDef::new(DeadLetterQueue::SubscriptionId)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(DeadLetterQueue::Topic).string().not_null())
                    .col(
                        ColumnDef::new(DeadLetterQueue::CallbackAddress)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(DeadLetterQueue::Payload).json().not_null())
                    .col(
                        ColumnDef::new(DeadLetterQueue::ErrorMessage)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(DeadLetterQueue::Attempts)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(DeadLetterQueue::Status)
                            .string()
                            .not_null()
                            .default("Unresolved"),
                    )
                    .col(
                        ColumnDef::new(DeadLetterQueue::FailedAt)
                            .date_time()
                            .not_null(),
                    )
                    .col(ColumnDef::new(DeadLetterQueue::ReplayedAt).date_time())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_dlq_status_failed")
                    .table(DeadLetterQueue::Table)
                    .col(DeadLetterQueue::Status)
                    .col(DeadLetterQueue::FailedAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(DeadLetterQueue::Table).to_owned())
            .await
    }
}

/// Column names of `dead_letter_queue`.
#[derive(DeriveIden)]
pub enum DeadLetterQueue {
    Table,
    Id,
    UserId,
    UserRole,
    Visibility,
    DeliveryId,
    EventId,
    SubscriptionId,
    Topic,
    CallbackAddress,
    Payload,
    ErrorMessage,
    Attempts,
    Status,
    FailedAt,
    ReplayedAt,
}
