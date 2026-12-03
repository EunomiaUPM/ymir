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

//! The services at the paths they had; each lives in its own crate.

pub use ymir_core::client;
pub use ymir_data::repo;
pub use ymir_issuer as issuer;
pub use ymir_issuer::HasIssuer;
pub use ymir_oauth::token_validator;
pub use ymir_vault as vault;
pub use ymir_vault::HasVault;
pub use ymir_verifier as verifier;
pub use ymir_verifier::HasVerifier;
pub use ymir_wallet_client as wallet;
pub use ymir_wallet_client::identity;
pub use ymir_wallet_client::{HasIdentity, HasWallet};
