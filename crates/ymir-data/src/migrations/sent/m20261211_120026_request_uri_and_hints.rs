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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use sea_orm_migration::prelude::*;

use crate::migrations::{json_to_text, text_to_json};

/// `sent_verifications` with the names of OpenID4VP 1.0, and `hints` stored as JSON.
#[derive(DeriveMigrationName)]
pub struct Migration;

const RENAMES: [(&str, &str); 2] = [
    ("pd_uri", "request_uri"),
    ("client_id_scheme", "client_id_prefix"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (from, to) in RENAMES {
            rename_column(manager, from, to).await?;
        }
        text_to_json(manager, "sent_interactions", "hints").await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        json_to_text(manager, "sent_interactions", "hints").await?;
        for (from, to) in RENAMES {
            rename_column(manager, to, from).await?;
        }
        Ok(())
    }
}

async fn rename_column(manager: &SchemaManager<'_>, from: &str, to: &str) -> Result<(), DbErr> {
    let stmt = Table::alter()
        .table(Alias::new("sent_verifications"))
        .rename_column(Alias::new(from), Alias::new(to))
        .to_owned();
    manager.alter_table(stmt).await
}
