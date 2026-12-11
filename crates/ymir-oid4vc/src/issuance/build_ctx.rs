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

#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What the issuer needs to build a credential, kept with the issuance (stored by ymir-data).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
pub struct BuildCtx {
    pub subject_name: String,
    pub holder_did: Option<String>,
    pub cert: Option<String>,
    pub vcs: Vec<String>,
    pub claims: Value,
}

impl BuildCtx {
    /// A context with only the subject and, when the client authenticated with one, its certificate.
    pub fn base(subject_name: impl Into<String>, cert: Option<String>) -> Self {
        Self {
            subject_name: subject_name.into(),
            holder_did: None,
            cert,
            vcs: Vec::new(),
            claims: Value::Null,
        }
    }
}
