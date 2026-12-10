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

//! Compact JWS: header, claims, `typ` and the key it names.

mod check;
mod claims;
mod header;
mod jwt_type;
mod key;
mod token;

pub use check::{JwksSource, JwtCheck, KeyTrust};
pub use claims::{JwtClaims, VcBody, VpBody};
pub use header::{JwtHeader, JwtHeaderTrait};
pub use jwt_type::{HasJwtType, JwtType};
pub use key::JwtKey;
pub use token::Jwt;
