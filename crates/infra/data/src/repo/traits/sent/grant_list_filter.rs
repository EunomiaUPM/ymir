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
use ymir_core::types::access::UserInfo;
use ymir_gnap::GrantStatus;
use ymir_gnap::grant_request::GrantKind;

/// Filter over the grants of one `kind` this connector sent.
///
/// Visibility: the caller's own grants, those requested under a role strictly below the
/// caller's, and those of anyone that are not `Private`. Users sharing the caller's exact role do
/// not see each other's private grants; the root sees them all. VC requests are created
/// `Public`, since credentials belong to the whole connector.
#[derive(Debug, Clone)]
pub struct SentGrantListFilter {
    /// Caller and the role it acts under; its own grants are always listed.
    pub tenant: UserInfo,
    /// Access-token grants or VC requests; a listing never mixes them.
    pub kind: GrantKind,
    pub participant_id_contains: Option<String>,
    pub nick_contains: Option<String>,
    pub status: Option<GrantStatus>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
