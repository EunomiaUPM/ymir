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

//! GNAP (RFC 9635) as profiled by GNAP4DS: grant messages, access tokens, continuation, and the
//! GNAP4DS access types (`grant_request::access`).

pub mod access_token;
pub mod continuation;
#[cfg(feature = "entities")]
pub mod entities;
pub mod errors;
pub mod finish;
pub mod grant_request;
pub mod grant_response;
mod status;

pub use status::GrantStatus;
