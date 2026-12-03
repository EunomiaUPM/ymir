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

mod issuer_trait;
pub mod oid4vci_1_0;
pub use issuer_trait::IssuerTrait;
#[cfg(feature = "mock")]
pub use issuer_trait::MockIssuerTrait;

/// Capability provider for the OpenID4VCI Credential Issuance service.
///
/// Binds issuance state logic to business orchestration modules, exposing cryptographic
/// signing capabilities for outbound credentials.
pub trait HasIssuer {
    /// Returns a reference-counted pointer to the active Issuer service trait object.
    fn issuer(&self) -> std::sync::Arc<dyn IssuerTrait>;
}
