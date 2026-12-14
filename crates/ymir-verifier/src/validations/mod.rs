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

//! Checks of a presentation and its credentials, and how each credential is tied to the holder.

#[cfg(feature = "gaiax")]
mod gaiax;
mod presented_vc;
mod vc;
mod vp;

#[cfg(feature = "gaiax")]
pub use gaiax::check_bindings;
pub use presented_vc::{Binding, PresentedVc};
pub use vc::verify_vc;
pub use vp::validate_vp_holder;
pub(crate) use vp::validate_nonce;
