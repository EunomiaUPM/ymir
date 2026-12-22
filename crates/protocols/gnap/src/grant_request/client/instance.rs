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

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{ClientDisplay, ClientKey};

/// The client instance of a grant request (RFC 9635 §2.3): its key, the software it is
/// (`class_id`) and how it presents itself.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Client {
    pub key: ClientKey,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<ClientDisplay>,
}

impl Client {
    /// The company it says it is, kept as the peer's nick.
    pub fn name(&self) -> Option<&str> {
        self.display.as_ref().map(|display| display.name.as_str())
    }

    /// What the AS keeps of it besides its name: `class_id`, `uri` and `logo_uri`, when given.
    pub fn extra_fields(&self) -> Value {
        let mut fields = Map::new();
        if let Some(class_id) = &self.class_id {
            fields.insert("class_id".to_string(), json!(class_id));
        }
        if let Some(display) = &self.display {
            if let Some(uri) = &display.uri {
                fields.insert("uri".to_string(), json!(uri));
            }
            if let Some(logo_uri) = &display.logo_uri {
                fields.insert("logo_uri".to_string(), json!(logo_uri));
            }
        }
        Value::Object(fields)
    }
}
