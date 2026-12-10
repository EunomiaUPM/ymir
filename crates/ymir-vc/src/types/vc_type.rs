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

//! A credential type: open, compared without case. Each crate declares the ones it knows as
//! `const`s (Gaia-X in ymir-gaiax, ours in [`crate::types::dataspace`]).

use std::borrow::Cow;
use std::convert::Infallible;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::hash::{Hash, Hasher};
use std::str::FromStr;

#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use ymir_core::impl_serde_via_str;

/// A credential type (`gx:VatID`, `DataSpaceParticipant`…), written as it came.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
pub struct VcType(Cow<'static, str>);

impl VcType {
    /// For the `const`s of each crate.
    pub const fn from_static(name: &'static str) -> Self {
        Self(Cow::Borrowed(name))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PartialEq for VcType {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for VcType {}

impl Hash for VcType {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for b in self.0.bytes() {
            state.write_u8(b.to_ascii_lowercase());
        }
    }
}

impl FromStr for VcType {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Cow::Owned(s.to_string())))
    }
}

impl Display for VcType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl_serde_via_str!(VcType);
