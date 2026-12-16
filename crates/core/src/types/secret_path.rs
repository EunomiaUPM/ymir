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

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

/// Where a secret of type `T` is kept in the vault: the same path for every backend. Each crate
/// declares the ones it reads next to their type.
pub struct SecretPath<T> {
    path: Cow<'static, str>,
    of: PhantomData<fn() -> T>,
}

impl<T> SecretPath<T> {
    pub const fn new(path: &'static str) -> Self {
        Self {
            path: Cow::Borrowed(path),
            of: PhantomData,
        }
    }

    /// A path built at runtime, e.g. one per user.
    pub fn owned(path: String) -> Self {
        Self {
            path: Cow::Owned(path),
            of: PhantomData,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.path
    }
}

impl<T> Clone for SecretPath<T> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            of: PhantomData,
        }
    }
}

impl<T> fmt::Debug for SecretPath<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)
    }
}

impl<T> fmt::Display for SecretPath<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)
    }
}
