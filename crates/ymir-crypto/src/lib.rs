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

//! Keys, certificates, DIDs, JWTs, Data Integrity proofs and the Signer/Verifier capabilities.

pub mod capabilities;
pub mod certs;
pub mod dids;
#[cfg(feature = "entities")]
pub mod entities;
pub mod integrity;
pub mod jwt;
pub mod keys;
mod verified;

pub use verified::{Verifiable, Verified};
