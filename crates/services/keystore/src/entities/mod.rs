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

//! Keys, entries, versions, commands and the audit payload.

mod audit_payload;
mod commands;
mod entry;
mod filters;
mod key;
mod metadata;
mod secret_value;
mod version;

pub use audit_payload::KeystoreAuditPayload;
pub(crate) use audit_payload::PARAMETER_TOPICS;
pub use commands::{
    EditParameterCommand, EditSecretCommand, NewParameterCommand, NewSecretCommand,
};
pub use entry::{Entry, SecretEntry};
pub use filters::PrefixFilter;
pub use key::{Key, KeyPrefix};
pub use metadata::Metadata;
pub use secret_value::SecretValue;
pub use version::Version;
