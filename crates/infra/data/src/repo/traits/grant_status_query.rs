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

//! `status` of a grant in a query, in any case; an unknown one is refused.

use serde::{Deserialize, Deserializer};
use ymir_gnap::GrantStatus;

const STATUSES: [&str; 4] = ["approved", "pending", "processing", "finalized"];

pub(crate) fn deserialize_status<'de, D>(deserializer: D) -> Result<Option<GrantStatus>, D::Error>
where
    D: Deserializer<'de>,
{
    let status = Option::<String>::deserialize(deserializer)?;
    let Some(status) = status.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    match status.to_ascii_lowercase().as_str() {
        "approved" => Ok(Some(GrantStatus::Approved)),
        "pending" => Ok(Some(GrantStatus::Pending)),
        "processing" => Ok(Some(GrantStatus::Processing)),
        "finalized" => Ok(Some(GrantStatus::Finalized)),
        _ => Err(serde::de::Error::unknown_variant(status, &STATUSES)),
    }
}
