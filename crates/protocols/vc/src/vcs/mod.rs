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

//! Verifiable credentials: the W3C document, its builder, its JWT form and [`EncodedVc`], the
//! credential as it travels.

mod doc;
mod encoded_vc;
mod jwt;

pub use doc::{
    IssuerObject, VcDocument, VcDocumentBuilder, VcEvidence, VcIssuer, VcRefreshService, VcSchema,
};
pub use encoded_vc::EncodedVc;
pub use jwt::{VcClaimsExt, VcJwtClaimsBuilder, VcPayload, VcPayloadV1};
