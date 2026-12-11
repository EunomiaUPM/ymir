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

#[cfg(feature = "sea-orm")]
use ymir_core::impl_seaorm_via_str;
use ymir_core::impl_str_enum;

/// The format a credential is issued in (OpenID4VCI 1.0 Appendix A).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VcFormat {
    JwtVcJson,
    JwtVcJsonLd,
    LdpVc,
    SdJwtVc,
    MsoMdoc,
    Other(String),
}

impl_str_enum!(VcFormat, ignore_case {
    JwtVcJson => "jwt_vc_json",
    JwtVcJsonLd => "jwt_vc_json-ld",
    LdpVc => "ldp_vc",
    SdJwtVc => "dc+sd-jwt" | "vc+sd-jwt",
    MsoMdoc => "mso_mdoc",
});

impl VcFormat {
    pub fn supported() -> &'static [VcFormat] {
        &[VcFormat::JwtVcJson]
    }
    pub fn is_supported(&self) -> bool {
        Self::supported().contains(self)
    }
}

#[cfg(feature = "sea-orm")]
impl_seaorm_via_str!(VcFormat, 32);
