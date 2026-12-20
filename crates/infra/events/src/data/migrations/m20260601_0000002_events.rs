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

//! The event store: canonical envelopes, with their indexes.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20260601_0000002_events"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Events::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Events::Id).string().not_null().primary_key())
                    .col(ColumnDef::new(Events::UserId).string().not_null())
                    .col(ColumnDef::new(Events::UserRole).string().not_null())
                    .col(ColumnDef::new(Events::Visibility).string_len(16).not_null())
                    .col(ColumnDef::new(Events::Topic).string().not_null())
                    .col(ColumnDef::new(Events::SourceCrate).string().not_null())
                    .col(
                        ColumnDef::new(Events::SchemaVersion)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(ColumnDef::new(Events::CorrelationId).string())
                    .col(ColumnDef::new(Events::TraceContext).string())
                    .col(ColumnDef::new(Events::Payload).json().not_null())
                    .col(ColumnDef::new(Events::Timestamp).date_time().not_null())
                    .col(ColumnDef::new(Events::CreatedAt).date_time().not_null())
                    .col(ColumnDef::new(Events::DispatchedAt).date_time().null())
                    .col(
                        ColumnDef::new(Events::SpecVersion)
                            .string_len(16)
                            .not_null()
                            .default("2.0"),
                    )
                    .col(ColumnDef::new(Events::Sequence).big_integer().null())
                    .col(
                        ColumnDef::new(Events::EventType)
                            .string_len(32)
                            .not_null()
                            .default("AuditLifecycle"),
                    )
                    .col(
                        ColumnDef::new(Events::Severity)
                            .string_len(16)
                            .not_null()
                            .default("Info"),
                    )
                    .col(ColumnDef::new(Events::Outcome).string_len(16).null())
                    .col(
                        ColumnDef::new(Events::DeliveryClass)
                            .string_len(32)
                            .not_null()
                            .default("AuditDurable"),
                    )
                    .col(
                        ColumnDef::new(Events::PayloadType)
                            .string()
                            .not_null()
                            .default("legacy.event.v1"),
                    )
                    .col(ColumnDef::new(Events::DataspaceId).string().null())
                    .col(ColumnDef::new(Events::ParticipantId).string().null())
                    .col(
                        ColumnDef::new(Events::Service)
                            .string()
                            .not_null()
                            .default("unknown"),
                    )
                    .col(
                        ColumnDef::new(Events::InstanceId)
                            .string()
                            .not_null()
                            .default("unknown"),
                    )
                    .col(
                        ColumnDef::new(Events::ActorType)
                            .string_len(32)
                            .not_null()
                            .default("SystemWorker"),
                    )
                    .col(
                        ColumnDef::new(Events::ActorId)
                            .string()
                            .not_null()
                            .default("system"),
                    )
                    .col(ColumnDef::new(Events::ActorParticipantId).string().null())
                    .col(ColumnDef::new(Events::ActorRole).string().null())
                    .col(ColumnDef::new(Events::SubjectKind).string().null())
                    .col(ColumnDef::new(Events::SubjectId).string().null())
                    .col(ColumnDef::new(Events::SubjectParentId).string().null())
                    .col(ColumnDef::new(Events::CausationId).string().null())
                    .col(ColumnDef::new(Events::AgreementId).string().null())
                    .col(ColumnDef::new(Events::TransferId).string().null())
                    .col(ColumnDef::new(Events::NegotiationId).string().null())
                    .col(ColumnDef::new(Events::GrantId).string().null())
                    .col(ColumnDef::new(Events::DatasetId).string().null())
                    .col(ColumnDef::new(Events::PeerId).string().null())
                    .col(
                        ColumnDef::new(Events::PayloadDigest)
                            .string_len(128)
                            .not_null()
                            .default(""),
                    )
                    .col(
                        ColumnDef::new(Events::Canonicalization)
                            .string_len(32)
                            .not_null()
                            .default("rfc8785-sha256"),
                    )
                    .col(ColumnDef::new(Events::Attestation).json().null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_events_topic")
                    .table(Events::Table)
                    .col(Events::Topic)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_events_timestamp")
                    .table(Events::Table)
                    .col(Events::Timestamp)
                    .to_owned(),
            )
            .await?;

        // Partial: the builder has no `WHERE` for indexes.
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE INDEX IF NOT EXISTS events_pending_idx ON events (created_at) WHERE dispatched_at IS NULL",
            )
            .await?;

        for index in [
            Index::create()
                .name("idx_events_participant_ts")
                .table(Events::Table)
                .col(Events::ParticipantId)
                .col(Events::Timestamp)
                .to_owned(),
            Index::create()
                .name("idx_events_category_outcome")
                .table(Events::Table)
                .col(Events::EventType)
                .col(Events::Outcome)
                .col(Events::Timestamp)
                .to_owned(),
            Index::create()
                .name("idx_events_subject")
                .table(Events::Table)
                .col(Events::SubjectKind)
                .col(Events::SubjectId)
                .to_owned(),
            Index::create()
                .name("idx_events_correlation")
                .table(Events::Table)
                .col(Events::CorrelationId)
                .to_owned(),
            Index::create()
                .name("idx_events_transfer_id")
                .table(Events::Table)
                .col(Events::TransferId)
                .to_owned(),
            Index::create()
                .name("idx_events_agreement_id")
                .table(Events::Table)
                .col(Events::AgreementId)
                .to_owned(),
            Index::create()
                .name("idx_events_grant_id")
                .table(Events::Table)
                .col(Events::GrantId)
                .to_owned(),
        ] {
            manager.create_index(index).await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Events::Table).to_owned())
            .await
    }
}

/// Column names of `events`.
#[derive(DeriveIden)]
pub enum Events {
    Table,
    Id,
    UserId,
    UserRole,
    Visibility,
    Topic,
    SourceCrate,
    SchemaVersion,
    CorrelationId,
    TraceContext,
    Payload,
    Timestamp,
    CreatedAt,
    DispatchedAt,
    SpecVersion,
    Sequence,
    EventType,
    Severity,
    Outcome,
    DeliveryClass,
    PayloadType,
    DataspaceId,
    ParticipantId,
    Service,
    InstanceId,
    ActorType,
    ActorId,
    ActorParticipantId,
    ActorRole,
    SubjectKind,
    SubjectId,
    SubjectParentId,
    CausationId,
    AgreementId,
    TransferId,
    NegotiationId,
    GrantId,
    DatasetId,
    PeerId,
    PayloadDigest,
    Canonicalization,
    Attestation,
}
