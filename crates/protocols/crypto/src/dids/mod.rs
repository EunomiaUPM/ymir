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

//! DIDs (`did:jwk`, `did:web`), their documents and key ids, and the agent's signing [`Identity`].

mod builder;
mod did;
mod did_type;
mod document;
mod identity;
mod identity_secrets;
mod jwk;
mod kid;
mod service;
mod ver_method;
mod web;

pub use builder::DidBuilder;
pub use did::Did;
pub use did_type::DidType;
pub use document::DidDocument;
pub use identity::Identity;
pub use identity_secrets::{IDENTITY_CERT, IDENTITY_PRIVATE_KEY, IDENTITY_PUBLIC_KEY};
pub use jwk::{JwkDid, JwkDidConfig};
pub use kid::Kid;
pub use service::{DidService, DidServiceType};
pub use ver_method::{VerificationMaterial, VerificationMethod};
pub use web::{WebDid, WebDidConfig};
