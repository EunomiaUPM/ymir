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

//! Errors of trust: a chain that reaches no anchor, a revoked link, a revocation not known, or a
//! certificate that is not what was asked for.

use std::fmt::{Display, Formatter};

use ymir_core::errors::{DomainError, ErrorClass, Errors};

/// Why a certificate is not trusted.
#[derive(Debug)]
pub enum TrustError {
    /// The chain reaches no trust anchor, or breaks on the way.
    Untrusted {
        why: String,
    },
    Revoked {
        subject: String,
        source: String,
    },
    RevocationUnknown {
        subject: String,
        why: String,
    },
    /// Trusted, but not the kind of certificate asked for (an EU qualified one of an organisation).
    NotQualified {
        why: String,
    },
}

impl Display for TrustError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Untrusted { why } | Self::NotQualified { why } => f.write_str(why),
            Self::Revoked { subject, source } => write!(f, "{subject} is revoked ({source})"),
            Self::RevocationUnknown { subject, why } => {
                write!(f, "{subject}: revocation could not be checked ({why})")
            }
        }
    }
}

impl std::error::Error for TrustError {}

impl DomainError for TrustError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Rejected
    }

    fn code(&self) -> u16 {
        match self {
            Self::Untrusted { .. } => 4410,
            Self::Revoked { .. } => 4420,
            Self::RevocationUnknown { .. } => 4430,
            Self::NotQualified { .. } => 4440,
        }
    }

    fn message(&self) -> &'static str {
        match self {
            Self::Untrusted { .. } => "Certificate not trusted",
            Self::Revoked { .. } => "Certificate revoked",
            Self::RevocationUnknown { .. } => "Certificate revocation not known",
            Self::NotQualified { .. } => "Certificate not qualified",
        }
    }
}

/// `Errors::untrusted(...)`, `Errors::cert_revoked(...)`, `Errors::revocation_unknown(...)` and
/// `Errors::not_qualified(...)`, available with this trait in scope.
pub trait TrustErrors {
    /// A [`TrustError::Untrusted`].
    fn untrusted(why: impl Into<String>) -> Errors;
    /// A [`TrustError::Revoked`].
    fn cert_revoked(subject: &str, source: &str) -> Errors;
    /// A [`TrustError::RevocationUnknown`].
    fn revocation_unknown(subject: &str, why: &str) -> Errors;
    /// A [`TrustError::NotQualified`].
    fn not_qualified(why: impl Into<String>) -> Errors;
}

impl TrustErrors for Errors {
    fn untrusted(why: impl Into<String>) -> Errors {
        Errors::domain(TrustError::Untrusted { why: why.into() })
    }

    fn cert_revoked(subject: &str, source: &str) -> Errors {
        Errors::domain(TrustError::Revoked {
            subject: subject.to_string(),
            source: source.to_string(),
        })
    }

    fn revocation_unknown(subject: &str, why: &str) -> Errors {
        Errors::domain(TrustError::RevocationUnknown {
            subject: subject.to_string(),
            why: why.to_string(),
        })
    }

    fn not_qualified(why: impl Into<String>) -> Errors {
        Errors::domain(TrustError::NotQualified { why: why.into() })
    }
}
