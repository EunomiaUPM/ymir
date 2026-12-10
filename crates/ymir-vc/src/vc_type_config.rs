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

use super::VcFormat;
use super::VcType;
#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use std::convert::Infallible;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::hash::{Hash, Hasher};
use std::str::FromStr;
use ymir_core::impl_serde_via_str;

/// A credential configuration id read as type and format. Equal by them; written back as it came,
/// since other issuers' ids are opaque (OID4VCI 1.0 §12.2.4); ours are `<type>_<format>`.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
pub struct VcTypeConfig {
    vc_type: VcType,
    format: VcFormat,
    id: String,
}

impl PartialEq for VcTypeConfig {
    fn eq(&self, other: &Self) -> bool {
        self.vc_type == other.vc_type && self.format == other.format
    }
}

impl Eq for VcTypeConfig {}

impl Hash for VcTypeConfig {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.vc_type.hash(state);
        self.format.hash(state);
    }
}

impl Display for VcTypeConfig {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.id)
    }
}

impl FromStr for VcTypeConfig {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let known_formats = [
            VcFormat::JwtVcJson,
            VcFormat::LdpVc,
            VcFormat::SdJwtVc,
            VcFormat::MsoMdoc,
        ];

        let (prefix, format) = known_formats
            .into_iter()
            .find_map(|f| {
                let suffix = format!("_{f}");
                s.strip_suffix(&suffix).map(|p| (p.to_string(), f))
            })
            .unwrap_or_else(|| {
                let (prefix, format_str) = s.rsplit_once('_').unwrap_or((s, ""));
                (prefix.to_string(), VcFormat::Other(format_str.to_string()))
            });

        let vc_type_str = prefix.replacen('_', ":", 1);
        let Ok(vc_type) = VcType::from_str(&vc_type_str);

        Ok(VcTypeConfig {
            vc_type,
            format,
            id: s.to_string(),
        })
    }
}

impl_serde_via_str!(VcTypeConfig);

impl VcTypeConfig {
    pub fn new(vc_type: VcType, format: VcFormat) -> Self {
        let id = format!("{}_{}", vc_type.to_string().replace(':', "_"), format);
        VcTypeConfig {
            vc_type,
            format,
            id,
        }
    }
    // The types are open since 0.11: which ones an issuer gives is its own list (heimdall's role).
    // pub fn supported() -> Vec<VcTypeConfig> {
    //     let mut configs = Vec::new();
    //     for vc_type in VcType::supported() {
    //         for format in VcFormat::supported() {
    //             configs.push(VcTypeConfig::new(vc_type.clone(), format.clone()));
    //         }
    //     }
    //     configs
    // }
    /// Whether its format is one ymir issues; the type is the issuer's to check.
    pub fn is_supported(&self) -> bool {
        VcFormat::supported().contains(&self.format)
    }
    pub fn vc_type(&self) -> &VcType {
        &self.vc_type
    }
    pub fn format(&self) -> &VcFormat {
        &self.format
    }
}
