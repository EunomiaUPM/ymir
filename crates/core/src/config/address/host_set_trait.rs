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

use super::{HostConfig, HostConfigTrait, HostSetConfig, Transport};

/// Shared behavior for component matrices managing multi-transport endpoints.
pub trait HostSetConfigTrait {
    // ===== EXTRACTION ANCHORS ====================================================================

    /// Returns a backing reference to the root centralized host matrix.
    fn hosts(&self) -> &HostSetConfig;

    /// Isolates the default required HTTP web layer network configurations.
    fn http(&self) -> &HostConfig {
        &self.hosts().http
    }

    /// Isolates the optional gRPC microservice transport configuration boundaries.
    fn grpc(&self) -> Option<&HostConfig> {
        self.hosts().grpc.as_ref()
    }

    // ===== STRING RESOLUTION WORKFLOWS ===========================================================

    /// Computes the complete exterior URI format containing target protocol schemes.
    fn url(&self, transport: Transport) -> String {
        self.host(transport).url()
    }

    /// Computes the internal boundary URI matching specialized network parameters.
    fn internal_url(&self, transport: Transport) -> String {
        self.host(transport).internal_url()
    }

    /// Resolves the raw domain name layout stripped from standard transport scheme prefixes.
    fn authority(&self, transport: Transport) -> String {
        self.host(transport).authority()
    }

    /// Recovers the external canonical secure gateway TLS port bindings.
    fn port(&self, transport: Transport) -> String {
        self.host(transport).port()
    }

    /// Recovers the internal secure private microservice network layer ports.
    fn internal_port(&self, transport: Transport) -> String {
        self.host(transport).internal_port()
    }

    // ===== ROUTING LOOKUP HELPERS ================================================================

    /// The host of `transport`.
    ///
    /// # Panics
    /// When that host is not configured (gRPC is optional).
    fn host(&self, transport: Transport) -> &HostConfig {
        let host = match transport {
            Transport::Http => Some(self.http()),
            Transport::Grpc => self.grpc(),
        };
        host.unwrap_or_else(|| panic!("{transport} host is not defined"))
    }
}
