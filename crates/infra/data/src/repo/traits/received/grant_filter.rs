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
use ymir_core::types::access::UserInfo;
use ymir_gnap::GrantStatus;
use ymir_gnap::grant_request::GrantKind;

use super::RecvGrantListFilter;
use crate::query::{QueryFilter, validate_date_range};
use crate::repo::traits::grant_status_query::deserialize_status;

/// The received-grant filter of a list query; `status` in any case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RecvGrantFilter {
    pub participant_nick: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_status"
    )]
    pub status: Option<GrantStatus>,
    pub kind: Option<GrantKind>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}

impl RecvGrantFilter {
    /// The repository filter for `user`'s role; `kind` when the query asks for none, and
    /// `also_visible`, the grants the caller sees for reasons outside ymir.
    pub fn list_filter(
        &self,
        user: &UserInfo,
        kind: GrantKind,
        also_visible: Vec<String>,
    ) -> RecvGrantListFilter {
        RecvGrantListFilter {
            role: user.role().clone(),
            kind: self.kind.clone().unwrap_or(kind),
            nick_contains: self.participant_nick.clone(),
            status: self.status.clone(),
            created_after: self.created_after,
            created_before: self.created_before,
            also_visible,
        }
    }
}

impl QueryFilter for RecvGrantFilter {
    fn is_empty(&self) -> bool {
        self.participant_nick.is_none()
            && self.status.is_none()
            && self.kind.is_none()
            && self.created_after.is_none()
            && self.created_before.is_none()
    }

    fn validate(&self) -> Outcome<()> {
        validate_date_range(self.created_after, self.created_before)
    }
}
