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

//! Whether a certificate chain reaches a trust anchor, how a caller applies that ([`TrustMode`],
//! [`RevocationUnknown`]), and what an API shows of a certificate.

mod cert_decision;
mod cert_trust_trait;
mod certificate_info;
mod chain_validator;
mod revocation_unknown;
mod trust_mode;
mod trust_notice;

pub use cert_decision::CertDecision;
pub use cert_trust_trait::CertTrustTrait;
pub use certificate_info::CertificateInfo;
pub use chain_validator::ChainValidator;
pub use revocation_unknown::RevocationUnknown;
pub use trust_mode::TrustMode;
pub use trust_notice::TrustNotice;
