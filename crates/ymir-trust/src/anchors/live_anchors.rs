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

use std::sync::Arc;

use arc_swap::ArcSwap;

use super::{AnchorSourceTrait, TrustAnchor};

/// Anchors that can be replaced while running, e.g. when their stored list changes.
#[derive(Default)]
pub struct LiveAnchors(ArcSwap<Vec<TrustAnchor>>);

impl LiveAnchors {
    pub fn set(&self, anchors: Vec<TrustAnchor>) {
        self.0.store(Arc::new(anchors));
    }
}

impl AnchorSourceTrait for LiveAnchors {
    fn anchors(&self) -> Arc<Vec<TrustAnchor>> {
        self.0.load_full()
    }
}
