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

//! Trust anchors: the authorities a chain has to reach, and where they come from.

mod anchor_entry;
mod anchor_source_trait;
mod assemble;
mod live_anchors;
mod trust_anchor;

pub use anchor_entry::AnchorEntry;
pub use anchor_source_trait::AnchorSourceTrait;
pub use assemble::assemble;
pub use live_anchors::LiveAnchors;
pub use trust_anchor::TrustAnchor;
