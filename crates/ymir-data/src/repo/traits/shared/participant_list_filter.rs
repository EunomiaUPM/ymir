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
use ymir_core::types::ParticipantType;
use ymir_core::types::access::UserInfo;

/// Participant filter; `ParticipantType::All` matches every type.
///
/// Visibility: a peer is listed if (a) the caller added it, (b) someone added it as not
/// `Private`, (c) someone whose role is strictly below the caller's added it, or (d) it has a
/// received grant under the caller's role or one below it, or a public one.
#[derive(Debug, Clone)]
pub struct ParticipantListFilter {
    /// Caller and the role it acts under.
    pub tenant: UserInfo,
    pub participant_type: ParticipantType,
    pub nick_contains: Option<String>,
    pub id_contains: Option<String>,
    pub saved_after: Option<DateTime<Utc>>,
    pub saved_before: Option<DateTime<Utc>>,
}
