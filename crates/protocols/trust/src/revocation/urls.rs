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

use x509_parser::prelude::*;
use ymir_crypto::certs::Certificate;

const OCSP_ACCESS: &str = "1.3.6.1.5.5.7.48.1";

pub(super) enum UrlKind {
    Ocsp,
    Crl,
}

/// The HTTP URLs of its OCSP responders (AIA) or of its CRLs (distribution points).
pub(super) fn urls(cert: &Certificate, kind: UrlKind) -> Vec<String> {
    let Ok((_, c)) = X509Certificate::from_der(cert.der()) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for ext in c.iter_extensions() {
        match (ext.parsed_extension(), &kind) {
            (ParsedExtension::AuthorityInfoAccess(aia), UrlKind::Ocsp) => {
                for desc in &aia.accessdescs {
                    if let (true, GeneralName::URI(uri)) = (
                        desc.access_method.to_id_string() == OCSP_ACCESS,
                        &desc.access_location,
                    ) {
                        found.push(uri.to_string());
                    }
                }
            }
            (ParsedExtension::CRLDistributionPoints(points), UrlKind::Crl) => {
                for point in points.iter() {
                    if let Some(DistributionPointName::FullName(names)) = &point.distribution_point
                    {
                        for name in names {
                            if let GeneralName::URI(uri) = name {
                                found.push(uri.to_string());
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    found.retain(|u| u.starts_with("http://") || u.starts_with("https://"));
    found
}
