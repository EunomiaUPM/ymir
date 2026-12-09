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

//! Access control: who the user is, their roles, and who sees a record.

mod roles;
mod traits;
#[cfg(feature = "axum")]
mod user_extractor;
mod user_info;
mod visibility;

pub use roles::RolePath;
pub use traits::{RoleTrait, UserTrait};
pub use user_info::{UserInfo, SYSTEM_USER_ID};
pub use visibility::Visibility;

/// Default header where the proxy in front forwards the signed-in user's token; each validator
/// says its own (`user_header` of the `keycloak` config). `Authorization` stays for the
/// protocols (GNAP, DSP, OID4VCI), whose tokens have to reach the server untouched.
pub const USER_TOKEN_HEADER: &str = "x-eunomia-user-token";
