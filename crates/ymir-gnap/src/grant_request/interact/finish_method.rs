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

#[cfg(feature = "sea-orm")]
use ymir_core::impl_seaorm_via_str;
use ymir_core::impl_str_enum;

#[derive(PartialEq, Eq, Debug, Clone)]
pub enum FinishMethod {
    Redirect,
    Push,
    Other(String),
}

impl_str_enum!(FinishMethod, ignore_case {
    Redirect => "redirect",
    Push => "push",
});

#[cfg(feature = "sea-orm")]
impl_seaorm_via_str!(FinishMethod, 32);
