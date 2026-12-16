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

//! Client side of the wallet (fafnir): [`WalletTrait`] and its fafnir implementation, the wallet
//! module and, with `axum`, its router.

pub mod config;
mod errors;
pub mod http;
pub mod services;
pub mod types;
mod wallet_module_trait;

use std::sync::Arc;

pub use errors::{WalletError, WalletErrors};
#[cfg(feature = "mock")]
pub use services::MockWalletTrait;
pub use services::WalletTrait;
pub use wallet_module_trait::WalletModuleTrait;

/// Gives a module access to the wallet.
pub trait HasWallet {
    fn wallet(&self) -> Arc<dyn WalletTrait>;
}
