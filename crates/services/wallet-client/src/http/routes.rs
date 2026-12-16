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

/// Paths of the wallet module's API, relative to where it is mounted; `WalletRouter` serves them
/// (with `axum`).
pub struct WalletRoutes;

impl WalletRoutes {
    pub const IS_LINKED: &'static str = "/is-linked";
    pub const LINK: &'static str = "/link";
    pub const KEY: &'static str = "/key";
    pub const KEYS: &'static str = "/keys";
    pub const KEY_BY_ID: &'static str = "/key/{id}";
    pub const DID: &'static str = "/did";
    pub const DID_BY_ID: &'static str = "/did/{id}";
    pub const DID_DEFAULT: &'static str = "/did/{id}/default";
    pub const DID_KEY: &'static str = "/did/{id}/key/{key_id}";
    pub const DID_DEFAULT_KEY: &'static str = "/did/{id}/key/default/{key_id}";
    pub const CREDENTIAL_BY_ID: &'static str = "/credential/{id}";
    pub const INFO: &'static str = "/info";
    pub const VCS: &'static str = "/vcs";
    pub const OID4VCI: &'static str = "/oid4vci";
    pub const OID4VP: &'static str = "/oid4vp";
    /// The `did:web` document, at the root of the host.
    pub const DID_DOC: &'static str = "/.well-known/did.json";
}
