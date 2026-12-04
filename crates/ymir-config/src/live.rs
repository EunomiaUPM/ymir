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

//! Config that changes at runtime. Each component keeps its editable part in one `static`
//! (`OnceLock<ArcSwap<T>>`); readers take a snapshot per use, a write replaces it whole.

use std::sync::Arc;

use arc_swap::ArcSwap;

/// Handle to the runtime config `T`: a `&'static` slot, so it is `Copy` and needs no `Arc`.
pub struct Live<T: 'static>(&'static ArcSwap<T>);

impl<T> Clone for Live<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Live<T> {}

impl<T: Send + Sync + 'static> Live<T> {
    /// Over a slot that lives for the whole process, e.g. `LIVE.get_or_init(..)`.
    pub fn from_static(slot: &'static ArcSwap<T>) -> Self {
        Self(slot)
    }

    /// A slot of its own, leaked: for tests and for one-off processes.
    pub fn leak(value: T) -> Self {
        Self(Box::leak(Box::new(ArcSwap::from_pointee(value))))
    }

    /// Snapshot for one use: consistent even if someone writes meanwhile.
    pub fn load(&self) -> Arc<T> {
        self.0.load_full()
    }

    /// Replaces the whole value; the caller validates it first.
    pub fn store(&self, value: T) {
        self.0.store(Arc::new(value));
    }

    /// A part of it for a service that must not know `T`, read on every [`LiveView::get`].
    pub fn view<U: 'static>(&self, part: fn(&T) -> U) -> LiveView<U> {
        let live = *self;
        LiveView(Arc::new(move || part(&live.load())))
    }
}

/// A part of some [`Live`] config, or a fixed value.
pub struct LiveView<U>(Arc<dyn Fn() -> U + Send + Sync>);

impl<U> Clone for LiveView<U> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<U: 'static> LiveView<U> {
    /// Always `value`: for configs that do not change, and for tests.
    pub fn fixed(value: U) -> Self
    where
        U: Clone + Send + Sync,
    {
        Self(Arc::new(move || value.clone()))
    }

    pub fn get(&self) -> U {
        (self.0)()
    }
}

impl<U> std::fmt::Debug for LiveView<U> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LiveView")
    }
}
