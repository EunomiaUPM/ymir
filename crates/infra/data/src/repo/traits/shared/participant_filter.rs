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
use serde::{Deserialize, Serialize};
use ymir_core::errors::Outcome;
use ymir_core::types::ParticipantType;
use ymir_core::types::access::UserInfo;

use super::ParticipantListFilter;
use crate::query::{QueryFilter, validate_date_range};

/// The participant filter of a list query (`?participantNick=…&createdAfter=…`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantFilter {
    #[serde(alias = "type")]
    pub r#type: Option<ParticipantType>,
    pub participant_nick: Option<String>,
    pub participant_id: Option<String>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}

impl ParticipantFilter {
    /// The repository filter for what `user` sees; every type when none is asked.
    pub fn list_filter(&self, user: &UserInfo) -> ParticipantListFilter {
        ParticipantListFilter {
            tenant: user.clone(),
            participant_type: self.r#type.clone().unwrap_or(ParticipantType::All),
            nick_contains: self.participant_nick.clone(),
            id_contains: self.participant_id.clone(),
            saved_after: self.created_after,
            saved_before: self.created_before,
        }
    }
}

impl QueryFilter for ParticipantFilter {
    fn is_empty(&self) -> bool {
        self.r#type.is_none()
            && self.participant_nick.is_none()
            && self.participant_id.is_none()
            && self.created_after.is_none()
            && self.created_before.is_none()
    }

    fn validate(&self) -> Outcome<()> {
        validate_date_range(self.created_after, self.created_before)
    }
}
