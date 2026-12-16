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

use std::str::FromStr;

use ymir_crypto::Verified;
use ymir_crypto::jwt::Jwt;
use ymir_vc::types::VcType;
use ymir_vc::vcs::{VcClaimsExt, VcPayload};

/// How a credential is tied to whoever presents it.
pub enum Binding {
    /// Its subject is the holder.
    Subject,
    /// The holder issued it: the described participant is the issuing one (CD 4.0.0 PA1.1).
    Issuer,
    /// Its subject is its own node (`…#cs`); a legal person of the holder has to point to it.
    Linked(String),
}

/// A verified credential of a presentation, and how it is tied to the holder.
pub struct PresentedVc {
    pub vc: Verified<Jwt<VcPayload>>,
    pub binding: Binding,
}

impl PresentedVc {
    pub fn types(&self) -> Vec<String> {
        self.vc.claims().vc_doc().r#type.as_slice().to_vec()
    }

    pub fn is(&self, wanted: &[VcType]) -> bool {
        self.types().iter().any(|t| {
            let Ok(t) = VcType::from_str(t);
            wanted.contains(&t)
        })
    }
}
