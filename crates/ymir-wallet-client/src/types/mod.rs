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

mod did_search;
mod identity;
mod oidc_uri;
mod presentation_choice;
pub mod waltid;

pub use did_search::DidSearch;
pub use identity::Identity;
// KeyRef is a reference to a key: it lives in ymir-crypto (ymir-data stores it).
pub use ymir_crypto::keys::KeyRef;
pub use oidc_uri::OidcUri;
pub use presentation_choice::{
    HeldCredential, PresentRequest, PresentationChoice, PresentationPreview,
};

// WalletInstance is configuration: it lives in ymir-config (which sits below this crate).
pub use ymir_config::types::WalletInstance;
