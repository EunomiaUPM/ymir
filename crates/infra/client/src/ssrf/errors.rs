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

use std::fmt::{Display, Formatter};

use ymir_core::errors::{DomainError, ErrorClass};

/// A target that fails the anti-SSRF checks or cannot be resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DnsSafetyError {
    /// Scheme, IP literal or hostname not allowed (`localhost`, `*.internal`…).
    ForbiddenHost(&'static str),
    /// The host resolves to a private, loopback or reserved IP.
    ForbiddenPrivateIp,
    ResolutionFailed,
}

impl Display for DnsSafetyError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ForbiddenHost(why) => f.write_str(why),
            Self::ForbiddenPrivateIp => {
                f.write_str("target host resolves to private, loopback, or reserved IP")
            }
            Self::ResolutionFailed => f.write_str("unable to resolve upstream target host"),
        }
    }
}

impl std::error::Error for DnsSafetyError {}

impl DomainError for DnsSafetyError {
    fn class(&self) -> ErrorClass {
        match self {
            Self::ForbiddenHost(_) | Self::ForbiddenPrivateIp => ErrorClass::Forbidden,
            Self::ResolutionFailed => ErrorClass::Upstream,
        }
    }

    fn code(&self) -> u16 {
        match self {
            Self::ForbiddenHost(_) => 4310,
            Self::ForbiddenPrivateIp => 4320,
            Self::ResolutionFailed => 1110,
        }
    }

    fn message(&self) -> &'static str {
        match self {
            Self::ForbiddenHost(_) => "Target host blocked",
            Self::ForbiddenPrivateIp => "Target host resolves to a private IP",
            Self::ResolutionFailed => "Target host not resolved",
        }
    }
}
