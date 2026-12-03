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

// Errors, types and capabilities live in ymir-core and the standards crates; reexported here at
// the paths they had (phase 3 moves the consumers to each crate's own paths).
pub use ymir_core::errors;
// pub use ymir_core::{capabilities, errors, types};

pub mod capabilities {
    pub use ymir_crypto::capabilities::*;
    pub use ymir_vc::{DEFAULT_STATUS_LIST_TTL_MS, VcStatusCheck};
}

pub mod types {
    pub use ymir_core::types::{http, oauth, participants};
    pub use ymir_crypto::{crypto, dids, jwt, keys};
    pub use ymir_data::listing;
    pub use ymir_gnap as gnap;
    pub use ymir_oid4vc::{issuance, verification};
    pub use ymir_vc::vps;

    pub mod secrets {
        pub use ymir_core::types::secrets::*;
        pub use ymir_crypto::PemHelper;
    }

    pub mod vcs {
        pub use ymir_oid4vc::issuance::build_ctx::BuildCtx;
        pub use ymir_oid4vc::verification::input_descriptor::InputDescriptor;
        pub use ymir_oid4vc::verification::vp_def::VPDef;
        pub use ymir_vc::*;

        pub mod vc_specs {
            pub use ymir_gaiax::{gx_issuer, gx_label, legal_person, legal_reg_number};
            pub use ymir_vc::vc_specs::*;
        }
    }

    pub mod wallet {
        pub use ymir_gaiax::ComplianceRequest;
        pub use ymir_wallet_client::types::*;
    }
}
pub use ymir_core::{impl_seaorm_via_str, impl_serde_via_str};

pub mod config;
pub mod data;
pub mod http;
pub mod modules;
pub mod services;
pub mod utils;
pub mod secret;
pub mod registry;
pub mod json_schema;
pub mod http_tracing;
pub mod telemetry;
pub mod serde_utils;
pub mod id_mac;
pub mod paginated_spec;
pub mod query;
pub mod batch_requests;
pub mod vault_utils;
pub mod boot;
pub mod module_loader;
#[cfg(feature = "redis")]
pub mod cache;
pub mod http_global_404;
pub mod oauth;
#[cfg(feature = "grpc")]
pub mod grpc;
