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

use super::HostConfigTrait;

/// Data representation wrapping single transport perimeter networking specs.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct HostConfig {
    /// Target routing scheme protocol (e.g. "http", "https").
    pub protocol: String,
    /// Host name or IP, without protocol or port (`localhost`, `agent.example.org`).
    pub host: String,
    /// Network ingress point exposed to multi-tenant ecosystems.
    pub port: Option<String>,
    /// Private cluster deployment container transport mapping boundary.
    pub internal_port: Option<String>,
}

impl HostConfig {
    /// `http://localhost:<port>`.
    pub fn local(port: &str) -> Self {
        Self {
            protocol: "http".to_string(),
            host: "localhost".to_string(),
            port: Some(port.to_string()),
            internal_port: None,
        }
    }
}

impl Default for HostConfig {
    fn default() -> Self {
        Self::local("8080")
    }
}

impl HostConfigTrait for HostConfig {
    fn host(&self) -> &HostConfig {
        self
    }
}
