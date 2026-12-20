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

//! Deliveries of each event to each subscription.

use sea_orm_migration::prelude::*;

use super::m20241123_0000001_subscriptions::Subscriptions;
use super::m20260601_0000002_events::Events;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20260601_0000003_event_deliveries"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(EventDeliveries::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(EventDeliveries::Id)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(EventDeliveries::UserId).string().not_null())
                    .col(
                        ColumnDef::new(EventDeliveries::UserRole)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(EventDeliveries::Visibility)
                            .string_len(16)
                            .not_null(),
                    )
                    .col(ColumnDef::new(EventDeliveries::EventId).string().not_null())
                    .col(
                        ColumnDef::new(EventDeliveries::SubscriptionId)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(EventDeliveries::Status).string().not_null())
                    .col(
                        ColumnDef::new(EventDeliveries::Attempts)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(ColumnDef::new(EventDeliveries::LastAttemptAt).date_time())
                    .col(ColumnDef::new(EventDeliveries::NextRetryAt).date_time())
                    .col(ColumnDef::new(EventDeliveries::ErrorMessage).string())
                    .col(ColumnDef::new(EventDeliveries::ResponseStatusCode).integer())
                    .col(ColumnDef::new(EventDeliveries::DeliveredAt).date_time())
                    .col(
                        ColumnDef::new(EventDeliveries::CreatedAt)
                            .date_time()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_event_deliveries_event")
                            .from(EventDeliveries::Table, EventDeliveries::EventId)
                            .to(Events::Table, Events::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_event_deliveries_subscription")
                            .from(EventDeliveries::Table, EventDeliveries::SubscriptionId)
                            .to(Subscriptions::Table, Subscriptions::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_deliveries_status_retry")
                    .table(EventDeliveries::Table)
                    .col(EventDeliveries::Status)
                    .col(EventDeliveries::NextRetryAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(EventDeliveries::Table).to_owned())
            .await
    }
}

/// Column names of `event_deliveries`.
#[derive(DeriveIden)]
pub enum EventDeliveries {
    Table,
    Id,
    UserId,
    UserRole,
    Visibility,
    EventId,
    SubscriptionId,
    Status,
    Attempts,
    LastAttemptAt,
    NextRetryAt,
    ErrorMessage,
    ResponseStatusCode,
    DeliveredAt,
    CreatedAt,
}
