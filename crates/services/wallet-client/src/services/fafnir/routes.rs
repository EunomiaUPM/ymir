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

/// Paths of fafnir's API, relative to its `/api/<version>`: fafnir serves them and
/// [`FafnirService`](super::FafnirService) calls them.
pub struct FafnirRoutes;

impl FafnirRoutes {
    pub const KEYS: &'static str = "/keys/all";
    pub const KEY_NEW: &'static str = "/keys/new";
    pub const KEY_BY_ID: &'static str = "/keys/{id}";

    pub const DIDS: &'static str = "/dids/all";
    pub const DID_NEW: &'static str = "/dids/new";
    pub const DID_DEFAULT: &'static str = "/dids/default";
    pub const DID_SET_DEFAULT: &'static str = "/dids/default/{id}";
    pub const DID_BY_ID: &'static str = "/dids/{id}";
    pub const DID_KEY: &'static str = "/dids/{id}/key/{key_id}";
    pub const DID_DEFAULT_KEY: &'static str = "/dids/{id}/key/default/{key_id}";

    pub const VCS: &'static str = "/vcs/all";
    pub const VC_STORE: &'static str = "/vcs/store";
    pub const VC_BY_ID: &'static str = "/vcs/{id}";

    pub const VCI_RESOLVE_OFFER: &'static str = "/vci/resolve_offer";
    pub const VCI_ACCEPT_OFFER: &'static str = "/vci/accept_offer";

    pub const VP_RESOLVE_REQUEST: &'static str = "/vp/resolve_request";
    pub const VP_PREVIEW: &'static str = "/vp/preview";
    pub const VP_PRESENT: &'static str = "/vp/present";
    pub const VP_REFUSE: &'static str = "/vp/refuse";

    pub const COMPLIANCE_REQUEST: &'static str = "/compliance/request";
}
