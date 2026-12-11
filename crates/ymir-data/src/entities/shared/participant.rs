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

use chrono::{DateTime, Utc};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use ymir_core::types::ParticipantType;
use ymir_core::types::access::UserInfo;

/// A peer this participant knows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(DeriveEntityModel), sea_orm(table_name = "participants"))]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub participant_id: String,
    pub participant_nick: String,
    pub participant_type: ParticipantType,
    pub base_url: String,
    pub saved_at: DateTime<Utc>,
    /// Updated by `touch` on each interaction.
    pub last_interaction: DateTime<Utc>,
    pub extra_fields: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub participant_id: String,
    pub participant_nick: String,
    pub participant_type: ParticipantType,
    pub base_url: String,
    pub extra_fields: Option<serde_json::Value>,
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        let now = Utc::now();
        Self {
            participant_id: plan.participant_id,
            participant_nick: plan.participant_nick,
            participant_type: plan.participant_type,
            base_url: plan.base_url,
            saved_at: now,
            last_interaction: now,
            extra_fields: plan.extra_fields.unwrap_or_else(|| serde_json::json!({})),
        }
    }
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}

/// Participant filter; `ParticipantType::All` matches every type.
///
/// Visibility: a peer is listed if (a) the caller added it, (b) someone added it as not
/// `Private`, (c) someone whose role is strictly below the caller's added it, or (d) it has a
/// received grant under the caller's role or one below it, or a public one.
#[derive(Debug, Clone)]
pub struct ListFilter {
    /// Caller and the role it acts under.
    pub tenant: UserInfo,
    pub participant_type: ParticipantType,
    pub nick_contains: Option<String>,
    pub id_contains: Option<String>,
    pub saved_after: Option<DateTime<Utc>>,
    pub saved_before: Option<DateTime<Utc>>,
}
