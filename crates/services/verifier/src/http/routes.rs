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

/// Paths of the OID4VP verifier: the agents mount their router under [`PREFIX`](Self::PREFIX), and
/// the service builds its URIs with them.
pub struct VerifierRoutes;

impl VerifierRoutes {
    pub const PREFIX: &'static str = "/verifier";
    /// Where the holder's wallet posts its presentation, by state; its
    /// [`base`](ymir_http::routes::base) is the verifier's response URI.
    pub const VERIFY: &'static str = "/verify/{state}";
    /// Signed Request Object of a verification, by state (OpenID4VP 1.0 `request_uri`).
    pub const REQUEST: &'static str = "/request/{state}";
}
