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

//! What a certificate declares about itself under eIDAS: QCStatements (ETSI EN 319 412-5) and
//! certificate policies (ETSI EN 319 411-2).

/// Subject attributes read from certificates.
pub mod oid {
    pub const COUNTRY: &str = "2.5.4.6";
    /// ETSI EN 319 412-1 legal person identifier, e.g. `VATES-B12345678`.
    pub const ORGANIZATION_IDENTIFIER: &str = "2.5.4.97";
    /// The QCStatements extension (RFC 3739; ETSI EN 319 412-5).
    pub const QC_STATEMENTS: &str = "1.3.6.1.5.5.7.1.3";
    /// QcCompliance: an EU qualified certificate.
    pub const QC_COMPLIANCE: &str = "0.4.0.1862.1.1";
    /// QcSSCD: its private key is in a qualified creation device.
    pub const QC_SSCD: &str = "0.4.0.1862.1.4";
    /// QcType, followed by `esign`, `eseal` or `web`.
    pub const QC_TYPE: &str = "0.4.0.1862.1.6";
    pub const QC_TYPE_ESIGN: &str = "0.4.0.1862.1.6.1";
    pub const QC_TYPE_ESEAL: &str = "0.4.0.1862.1.6.2";
    pub const QC_TYPE_WEB: &str = "0.4.0.1862.1.6.3";
    /// ETSI EN 319 411-2 policies of a qualified certificate for a legal person (QCP-l, QCP-l-qscd).
    pub const QCP_LEGAL: [&str; 2] = ["0.4.0.194112.1.1", "0.4.0.194112.1.3"];
    /// The same for a natural person (QCP-n, QCP-n-qscd).
    pub const QCP_NATURAL: [&str; 2] = ["0.4.0.194112.1.0", "0.4.0.194112.1.2"];
}

/// What a certificate declares about itself: its QCStatements and its policies.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CertProfile {
    /// QcCompliance: an EU qualified certificate.
    pub qualified: bool,
    /// QcSSCD: its key is in a qualified creation device.
    pub qscd: bool,
    /// QcType: `esign` (natural person), `eseal` (legal person), `web`.
    pub qc_types: Vec<String>,
    /// Policy OIDs, dotted.
    pub policies: Vec<String>,
}

impl CertProfile {
    /// Issued to a legal person (seal, or a QCP-l policy).
    pub fn for_legal_person(&self) -> bool {
        self.qc_types.iter().any(|t| t == "eseal")
            || self
                .policies
                .iter()
                .any(|p| oid::QCP_LEGAL.contains(&p.as_str()))
    }

    /// Issued to a natural person (QCP-n policy), a representative of an organisation included.
    pub fn for_natural_person(&self) -> bool {
        self.policies
            .iter()
            .any(|p| oid::QCP_NATURAL.contains(&p.as_str()))
    }
}

/// QCStatements ::= SEQUENCE OF SEQUENCE { statementId OID, statementInfo ANY OPTIONAL }.
pub(super) fn read_qc_statements(der: &[u8], profile: &mut CertProfile) {
    let Ok((_, statements)) = x509_parser::der_parser::parse_der(der) else {
        return;
    };
    let Ok(statements) = statements.as_sequence() else {
        return;
    };
    for statement in statements {
        let Ok(parts) = statement.as_sequence() else {
            continue;
        };
        let Some(id) = parts
            .first()
            .and_then(|p| p.as_oid().ok())
            .map(|o| o.to_id_string())
        else {
            continue;
        };
        match id.as_str() {
            oid::QC_COMPLIANCE => profile.qualified = true,
            oid::QC_SSCD => profile.qscd = true,
            oid::QC_TYPE => {
                let types = parts
                    .get(1)
                    .and_then(|p| p.as_sequence().ok())
                    .into_iter()
                    .flatten();
                for t in types.filter_map(|t| t.as_oid().ok().map(|o| o.to_id_string())) {
                    let name = match t.as_str() {
                        oid::QC_TYPE_ESIGN => "esign",
                        oid::QC_TYPE_ESEAL => "eseal",
                        oid::QC_TYPE_WEB => "web",
                        _ => continue,
                    };
                    profile.qc_types.push(name.to_string());
                }
            }
            _ => {}
        }
    }
}
