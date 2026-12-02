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

#[cfg(feature = "client")]
mod client;
mod ids;
mod one_or_many;
mod parse;
mod present;
#[cfg(feature = "client")]
mod response;
mod token;
mod verified;

#[cfg(feature = "client")]
pub use client::{http_client, protocol_client, stream_client};
pub use ids::*;
pub use one_or_many::OneOrMany;
pub use parse::*;
pub use present::*;
#[cfg(feature = "client")]
pub use response::*;
pub use token::*;
pub use verified::{Verifiable, Verified};
