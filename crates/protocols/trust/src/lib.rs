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

//! Trust: whether a certificate chain reaches a trust anchor and whether its links are revoked,
//! and the EU trusted lists anchors come from. No database, bus or workers: the keystore keeps the
//! anchors and refreshes the lists.

pub mod anchors;
pub mod cert;
mod errors;
mod fetch;
pub mod revocation;
pub mod trustlist;

pub use anchors::{AnchorEntry, TrustAnchor};
pub use cert::{
    CertDecision, CertTrustTrait, CertificateInfo, ChainValidator, RevocationUnknown, TrustMode,
    TrustNotice,
};
pub use errors::{TrustError, TrustErrors};
pub use revocation::{RevocationChecker, RevocationStatus};
pub use trustlist::{ListInfo, RefreshStep, StoredTrustList, TrustList, TrustListConfig};
