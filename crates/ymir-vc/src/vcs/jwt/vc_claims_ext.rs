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

use ymir_crypto::jwt::JwtClaims;

use super::VcPayload;
use crate::vcs::VcDocument;

/// The credential of a VC's JWT claims.
pub trait VcClaimsExt {
    fn vc_doc(&self) -> &VcDocument;
    fn vc_doc_mut(&mut self) -> &mut VcDocument;
}

impl VcClaimsExt for JwtClaims<VcPayload> {
    fn vc_doc(&self) -> &VcDocument {
        self.body().doc()
    }

    fn vc_doc_mut(&mut self) -> &mut VcDocument {
        self.body_mut().doc_mut()
    }
}
