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

mod gaiax;
pub mod oid4vp_1_0;
pub mod oid4vp_draft20;
pub mod validators;
mod verifier_trait;

#[cfg(feature = "mock")]
pub use verifier_trait::MockVerifierTrait;
pub use verifier_trait::VerifierTrait;

/// Capability provider for the OpenID4VP Presentation Verification service.
///
/// Used by verification-enabled endpoints to validate presentation exchanges
/// without directly binding the router to concrete architecture engines.
pub trait HasVerifier {
    /// Returns a reference-counted pointer to the active Verifier service trait object.
    fn verifier(&self) -> std::sync::Arc<dyn VerifierTrait>;
}
