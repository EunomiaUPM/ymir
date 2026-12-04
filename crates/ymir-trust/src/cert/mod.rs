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

//! Whether a certificate chain reaches a trust anchor.

mod chain;

pub use chain::ChainValidator;

use ymir_core::errors::Outcome;
use ymir_crypto::keys::Certificate;

/// What a trusted chain came to.
#[derive(Clone, Debug)]
pub struct CertDecision {
    /// Subject of the anchor reached.
    pub anchor: String,
    pub provider: Option<String>,
    /// Subjects from the leaf up to the anchor.
    pub path: Vec<String>,
    /// Subject of the leaf.
    pub subject: String,
    /// ETSI EN 319 412-1 identifier of the leaf, e.g. `VATES-B12345678`.
    pub organization_identifier: Option<String>,
    pub country: Option<String>,
    /// When the leaf expires, as a Unix timestamp.
    pub not_after: i64,
}

#[async_trait::async_trait]
pub trait CertTrust: Send + Sync {
    /// Checks `chain`: the leaf first, then any intermediates the holder sent.
    async fn check(&self, chain: &[Certificate]) -> Outcome<CertDecision>;
}
