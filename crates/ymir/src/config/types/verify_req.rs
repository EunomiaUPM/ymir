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

use serde::{Deserialize, Serialize};

use crate::config::traits::VerifyReqConfigTrait;
use crate::types::vcs::VcRequirement;
use crate::types::verification::RequestPassing;

/// Verification compliance matrix specifying required credential parameters and trust anchors.
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct VerifyReqConfig {
    /// Toggle controlling whether identity chains can anchor on public key infrastructure certificates.
    pub is_cert_allowed: bool,
    /// Toggle specifying if structural certificate authorization skips administrative queues.
    pub auto_approve_cert: bool,
    /// The credentials asked for, every entry: a type, `[A, B]` (any one), or `one_of` options
    /// (an option of several types needs all of them).
    pub vcs_requested: Vec<VcRequirement>,
    #[serde(default)]
    pub request_passing: RequestPassing
}

impl VerifyReqConfigTrait for VerifyReqConfig {
    fn verify_req_config(&self) -> &VerifyReqConfig {
        self
    }
}
