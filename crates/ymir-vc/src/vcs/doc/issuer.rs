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

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// `issuer`: its URL, usually a DID, or an object with it and more (VC DM 2.0 §4.7). The id is
/// kept as text: any URL is valid here, not only the DID methods ymir resolves.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum VcIssuer {
    Id(String),
    Object(IssuerObject),
}

impl VcIssuer {
    /// The issuer by its id alone.
    pub fn id_only(id: impl Into<String>) -> Self {
        VcIssuer::Id(id.into())
    }

    /// The issuer with a display name.
    pub fn named(id: impl Into<String>, name: impl Into<String>) -> Self {
        VcIssuer::Object(IssuerObject {
            id: id.into(),
            name: Some(Value::String(name.into())),
            extra: Map::new(),
        })
    }

    pub fn id(&self) -> &str {
        match self {
            VcIssuer::Id(id) => id,
            VcIssuer::Object(object) => &object.id,
        }
    }
}

/// `issuer` as an object: only `id` is required; the rest is kept as it came.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IssuerObject {
    pub id: String,
    /// A string or a language object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Value>,
    /// `description`, `image`… whatever else it carries.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
