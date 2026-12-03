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

//! Verifiable credentials and presentations: types, W3C data models, JWT forms and status lists.

pub mod bitstring;
pub mod doc;
pub mod jwt;
mod vc_format;
pub mod vc_issuer;
pub mod vc_specs;
mod vc_requirement;
mod vc_type;
mod vc_type_config;
mod w3c_data_model;
pub mod vps;
mod rejection;
#[cfg(feature = "client")]
mod status_check;

// OID4VC types, now in ymir-oid4vc (the facade still offers them as crate::…).
// pub use crate::types::issuance::build_ctx::BuildCtx;
// pub use crate::types::verification::input_descriptor::InputDescriptor;
// pub use crate::types::verification::vp_def::VPDef;
pub use bitstring::*;
pub use jwt::{VcJwtClaimsBuilder, VcPayload, VcPayloadV1};
pub use vc_format::VcFormat;
pub use vc_issuer::*;
pub use vc_requirement::VcRequirement;
pub use vc_type::{GAIA_X_CONTEXT, VcType};
pub use vc_type_config::VcTypeConfig;
pub use w3c_data_model::*;
pub use rejection::Rejection;
#[cfg(feature = "client")]
pub use status_check::*;
