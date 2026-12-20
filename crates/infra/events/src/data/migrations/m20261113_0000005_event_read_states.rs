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

//! What each reader has read.

use sea_orm_migration::prelude::*;

use super::m20260601_0000002_events::Events;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261113_0000005_event_read_states"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(EventReadStates::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(EventReadStates::EventId).string().not_null())
                    .col(
                        ColumnDef::new(EventReadStates::ReaderId)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(EventReadStates::ReadAt)
                            .date_time()
                            .not_null(),
                    )
                    .primary_key(
                        Index::create()
                            .col(EventReadStates::EventId)
                            .col(EventReadStates::ReaderId),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_event_read_states_event")
                            .from(EventReadStates::Table, EventReadStates::EventId)
                            .to(Events::Table, Events::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_event_read_states_reader")
                    .table(EventReadStates::Table)
                    .col(EventReadStates::ReaderId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(EventReadStates::Table).to_owned())
            .await
    }
}

/// Separated per-user UI read state projection (`event_read_states`).
#[derive(DeriveIden)]
pub enum EventReadStates {
    Table,
    EventId,
    ReaderId,
    ReadAt,
}
