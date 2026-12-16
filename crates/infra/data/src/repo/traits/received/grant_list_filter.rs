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
use ymir_core::types::access::RolePath;
use ymir_gnap::GrantStatus;
use ymir_gnap::grant_request::GrantKind;

/// Filter over grants this connector received.
///
/// Visibility: grants assigned to the caller's role or to a role below it, any `Public` one, and
/// those in `also_visible`.
#[derive(Debug, Clone)]
pub struct RecvGrantListFilter {
    /// The caller's role.
    pub role: RolePath,
    pub kind: GrantKind,
    pub nick_contains: Option<String>,
    pub status: Option<GrantStatus>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
    /// Grants the caller also sees for reasons outside ymir (ds-agent: those of its datasets).
    pub also_visible: Vec<String>,
}
