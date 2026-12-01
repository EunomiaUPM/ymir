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

mod country_company_number;
mod eori;
mod euid;
mod leicode;
mod local_reg_number;
mod taxid;
mod vatid;

pub use country_company_number::*;
pub use eori::*;
pub use euid::*;
pub use leicode::*;
pub use local_reg_number::*;
pub use taxid::*;
pub use vatid::*;
