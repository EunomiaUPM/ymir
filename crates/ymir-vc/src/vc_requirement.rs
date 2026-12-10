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

use std::fmt::{self, Display, Formatter};

#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};

use crate::VcType;
use ymir_core::utils::OneOrMany;

/// One entry of the credentials asked for; every entry is required.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
#[serde(untagged)]
pub enum VcRequirement {
    /// `A`, or `[A, B]`: a credential of any one of these types.
    AnyOf(OneOrMany<VcType>),
    /// `one_of: [[A, B], C]`: one of these options; an option of several types needs all of them.
    OneOf { one_of: Vec<OneOrMany<VcType>> },
}

impl VcRequirement {
    /// The options, each the types it needs together.
    pub fn options(&self) -> Vec<Vec<VcType>> {
        match self {
            Self::AnyOf(types) => types.iter().map(|t| vec![t.clone()]).collect(),
            Self::OneOf { one_of } => one_of
                .iter()
                .map(|option| option.as_slice().to_vec())
                .collect(),
        }
    }

    /// The type, when it asks for exactly one.
    pub fn single(&self) -> Option<&VcType> {
        match self {
            Self::AnyOf(types) => types.single().ok(),
            Self::OneOf { .. } => None,
        }
    }

    /// The first option whose types are all in `types`.
    pub fn met_by(&self, types: &[VcType]) -> Option<Vec<VcType>> {
        self.options()
            .into_iter()
            .find(|option| option.iter().all(|t| types.contains(t)))
    }

    pub fn is_met_by(&self, types: &[VcType]) -> bool {
        self.met_by(types).is_some()
    }
}

impl From<VcType> for VcRequirement {
    fn from(vc_type: VcType) -> Self {
        Self::AnyOf(OneOrMany::One(vc_type))
    }
}

/// `A`, `A | B`, or `A + B | C`.
impl Display for VcRequirement {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let options: Vec<String> = self
            .options()
            .iter()
            .map(|option| {
                option
                    .iter()
                    .map(VcType::to_string)
                    .collect::<Vec<_>>()
                    .join(" + ")
            })
            .collect();
        write!(f, "{}", options.join(" | "))
    }
}
