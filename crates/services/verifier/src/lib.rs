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

//! Presentation verifier of the agents: [`VerifierTrait`] and its OpenID4VP 1.0 implementation, the
//! checks of a presentation and its credentials, the credentials it asks for ([`RequestedVcs`]) and,
//! with `gaiax`, the Gaia-X links between them.

pub mod http;
mod requested_vcs;
pub mod services;
pub mod validations;

use std::sync::Arc;

pub use requested_vcs::RequestedVcs;
#[cfg(feature = "mock")]
pub use services::MockVerifierTrait;
pub use services::VerifierTrait;

/// Gives a module access to the verifier.
pub trait HasVerifier {
    fn verifier(&self) -> Arc<dyn VerifierTrait>;
}
