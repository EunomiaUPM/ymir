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

//! What the agent keeps as its own (system) parameters: its certificate, its editable config
//! sections, the trust anchors and the EU trusted lists, and the listeners that react to changes.

mod anchors;
mod config_sections;
mod identity;
mod listener;
mod trust_list;

use ymir_core::types::access::{SYSTEM_USER_ID, UserInfo};

pub use anchors::{ANCHORS_KEY, EU_LIST_KEY, anchors_listeners, load_anchors};
pub use config_sections::{
    ConfigSections, SectionEdit, SectionView, TRUST_LIST_SECTION, section_key,
};
pub use identity::{
    CertificateUpload, EXAMPLE_FINGERPRINTS, IDENTITY_KEY, IdentityInfo, IdentityStore,
    KEEP_TEST_KEY,
};
pub use listener::KeystoreListener;
pub use trust_list::TrustListWorker;

/// The agent itself, owner of the system parameters.
pub(crate) fn system_user() -> UserInfo {
    ymir_oauth::acting_as(SYSTEM_USER_ID)
}
