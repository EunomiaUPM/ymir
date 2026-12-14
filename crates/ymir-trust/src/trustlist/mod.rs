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

//! The EU trusted lists (ETSI TS 119 612: the LOTL and each country's list): reading them, which
//! of their services count as anchors, and what the keystore keeps of them. No storage here.
//!
//! TODO: the XAdES signature of the lists is not verified; the HTTPS of the download is trusted
//! instead. Missing: canonicalise the XML (exclusive C14N), check the digests of `SignedInfo` and
//! of the XAdES signed properties, verify the signature and pin the signer: the LOTL's against
//! the Commission certificates published in the Official Journal, each national list's against
//! the ones its LOTL pointer lists. Risk: a proxy, a forged DNS answer or a tampered mirror could
//! add an anchor. Options: the `xml-sec` crate (pure Rust, young) or DSS (the Commission's Java
//! library) as a separate service.

mod list_info;
mod list_pointer;
mod listed_service;
mod refresh_step;
mod stored_trust_list;
mod trust_list;
mod trust_list_config;

pub use list_info::ListInfo;
pub use list_pointer::ListPointer;
pub use listed_service::ListedService;
pub use refresh_step::RefreshStep;
pub use stored_trust_list::StoredTrustList;
pub use trust_list::TrustList;
pub use trust_list_config::{EU_LOTL_URL, TrustListConfig};
