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


use super::HostConfig;

/// Structural behavior defining extraction rules over a single isolated host envelope.
pub trait HostConfigTrait {
    // ===== EXTRACTION ANCHORS ====================================================================

    /// References the baseline structural host schema targets.
    fn host(&self) -> &HostConfig;

    // ===== METRIC COMPUTATION ENGINE =============================================================

    /// Resolves the complete outward facing web service address layout.
    fn url(&self) -> String {
        match self.host().port.as_ref() {
            Some(port) => format!("{}://{}:{}", self.host().protocol, self.host().host, port),
            None => format!("{}://{}", self.host().protocol, self.host().host),
        }
    }

    /// Resolves the backchannel mesh cluster network service address structure.
    fn internal_url(&self) -> String {
        format!(
            "{}://{}:{}",
            self.host().protocol,
            self.host().host,
            self.host().internal_port()
        )
    }

    /// Strips standard protocol headers, isolating network address names.
    fn authority(&self) -> String {
        match self.host().port.as_ref() {
            Some(port) => format!("{}:{}", self.host().host, port),
            None => self.host().host.clone(),
        }
    }

    /// Returns designated external ports falling back to the standard `443` secure TLS baseline.
    fn port(&self) -> String {
        self.host()
            .port
            .clone()
            .unwrap_or_else(|| "443".to_string())
    }

    /// Returns inner container ports, defaulting to standard TLS port boundaries when unmapped.
    fn internal_port(&self) -> String {
        self.host()
            .internal_port
            .clone()
            .unwrap_or_else(|| self.port())
    }
}
