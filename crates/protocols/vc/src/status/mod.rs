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

//! Bitstring Status List (W3C): the bits, the entries and lists, and checking a VC against them.

mod bitstring;
#[cfg(feature = "client")]
mod check;
mod list;

pub use bitstring::{Bitstring, MIN_STATUS_LIST_BITS};
#[cfg(feature = "client")]
pub use check::{DEFAULT_STATUS_LIST_TTL_MS, VcStatusCheck};
pub use list::{
    BITSTRING_STATUS_LIST, BITSTRING_STATUS_LIST_CREDENTIAL, BITSTRING_STATUS_LIST_ENTRY,
    BitstringStatusList, BitstringStatusListEntry, StatusPurpose, VcStatus,
};
