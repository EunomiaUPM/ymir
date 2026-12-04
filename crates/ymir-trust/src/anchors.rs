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

//! Trust anchors: the authorities a chain has to reach, and where they come from.

use std::sync::Arc;

use ymir_core::errors::Outcome;
use ymir_crypto::keys::Certificate;

/// An authority trusted as the root of a chain.
#[derive(Clone)]
pub struct TrustAnchor {
    pub cert: Certificate,
    /// Trust service provider, e.g. `FNMT-RCM`.
    pub provider: Option<String>,
    /// ISO 3166 country of the provider.
    pub country: Option<String>,
}

impl TrustAnchor {
    pub fn new(cert: Certificate) -> Self {
        Self { cert, provider: None, country: None }
    }

    pub fn from_pem(pem: &str) -> Outcome<Self> {
        Ok(Self::new(Certificate::try_from_pem(pem)?))
    }

    pub fn with_provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    pub fn with_country(mut self, country: impl Into<String>) -> Self {
        self.country = Some(country.into());
        self
    }
}

/// The anchors in use, as a snapshot.
pub trait AnchorSource: Send + Sync {
    fn anchors(&self) -> Arc<Vec<TrustAnchor>>;
}

/// A fixed list of anchors.
pub struct FixedAnchors(Arc<Vec<TrustAnchor>>);

impl FixedAnchors {
    pub fn new(anchors: Vec<TrustAnchor>) -> Self {
        Self(Arc::new(anchors))
    }
}

impl AnchorSource for FixedAnchors {
    fn anchors(&self) -> Arc<Vec<TrustAnchor>> {
        self.0.clone()
    }
}
