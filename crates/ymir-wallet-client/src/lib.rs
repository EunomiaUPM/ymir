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

//! Client side of the Fafnir wallet: service, identity manager, flow module and router.

pub mod errors;
pub mod fafnir;
mod wallet_info;
mod wallet_trait;
#[deprecated(note = "WaltId wallet adapter has been retired; use fafnir instead")]
pub mod walt_id;

pub use wallet_info::WalletInfo;
#[cfg(feature = "mock")]
pub use wallet_trait::MockWalletTrait;
pub use wallet_trait::WalletTrait;

pub mod identity;
mod module;
mod router;
pub mod types;

pub use module::WalletModuleTrait;
pub use router::WalletRouter;

use std::sync::Arc;

use identity::IdentityTrait;

/// Capability provider for the Decentralized Identity Wallet core service.
///
/// Implemented by high-level business modules to pass down wallet operations
/// (such as DID management and verifiable presentation generation) into HTTP request states.
pub trait HasWallet {
    /// Returns a reference-counted pointer to the active Wallet service trait object.
    fn wallet(&self) -> Arc<dyn WalletTrait>;
}

/// Capability provider for the Hot In-Memory Active Identity Manager.
///
/// Binds asynchronous state logic to runtime components, allowing business modules
/// to load, mutably lock, and synchronize the active default DID state across threads.
pub trait HasIdentity {
    /// Returns a reference-counted pointer to the live Identity manager trait object.
    fn identity(&self) -> Arc<dyn IdentityTrait>;
}
