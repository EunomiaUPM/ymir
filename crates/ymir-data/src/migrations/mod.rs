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

//! The sea-orm migrations, by area; each consumer runs the areas and shared tables it uses.

#[cfg(any(feature = "received", feature = "sent"))]
mod json_column;

#[cfg(feature = "received")]
pub mod received;
#[cfg(feature = "sent")]
pub mod sent;
#[cfg(feature = "shared")]
pub mod shared;
#[cfg(feature = "wallet")]
pub mod wallet;

#[cfg(any(feature = "received", feature = "sent"))]
pub(crate) use json_column::{json_to_text, text_to_json};
