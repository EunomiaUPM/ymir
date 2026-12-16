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

//! Keystore: versioned parameters and secrets used by connectors and services.
//!
//! Secrets live in the database, or in Vault when a real Vault is configured. Other crates read
//! them in-process through [`SecretStoreTrait`] and [`ParameterStoreTrait`]; [`KeystoreModule`] also serves
//! them under `{api}/keystore`, with whatever the host nests there. Entries belong to a user, or
//! to the agent itself (owner `system`, root only, under `/system`; in dev the static user is `system`).
//!
//! Modules: [`entities`] (keys, entries, versions, secret values), [`services`] (the stores),
//! [`system`] (the agent's own parameters), [`data`], [`http`] (with its routes), [`setup`].

pub mod data;
pub mod entities;
mod errors;
pub mod http;
pub mod services;
pub mod setup;
pub mod system;

/// Context of the keystore API.
pub const EUNOMIA_KEYSTORE_CONTEXT_URL: &str =
    "https://w3id.org/eunomia/v1/keystore-context.jsonld";

pub use data::migrations::get_keystore_migrations;
pub use entities::{Entry, Key, KeyPrefix, KeystoreAuditPayload, SecretEntry, SecretValue};
pub use errors::{EntryKind, KeystoreError, KeystoreErrors};
pub use services::parameters::ParameterStoreTrait;
pub use services::secrets::SecretStoreTrait;
pub use setup::{KeystoreModule, KeystoreStores};
pub use system::{
    ANCHORS_KEY, ConfigSections, EU_LIST_KEY, IDENTITY_KEY, IdentityInfo, IdentityStore,
    KeystoreListener, SectionEdit, SectionView, TRUST_LIST_SECTION, TrustListWorker,
    anchors_listeners, load_anchors,
};
