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


//! Config sections that change at runtime: their rules ([`EditableTrait`]) and the error when one
//! is broken ([`InvalidSectionError`], 4520).

mod editable_trait;
mod invalid_section;

pub use editable_trait::EditableTrait;
pub use invalid_section::{InvalidSectionError, InvalidSectionErrors};
