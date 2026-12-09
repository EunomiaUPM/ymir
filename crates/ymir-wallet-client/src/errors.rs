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

use http::StatusCode;
use ymir_core::errors::{AnyError, DomainError, ErrorClass, Errors, HttpContext};

/// The wallet answered with an error or could not be reached.
#[derive(Debug)]
pub struct WalletError {
    pub ctx: HttpContext,
    pub reason: String,
}

impl Display for WalletError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl std::error::Error for WalletError {}

impl DomainError for WalletError {
    fn class(&self) -> ErrorClass {
        ErrorClass::Upstream
    }
    fn code(&self) -> u16 {
        1200
    }
    fn message(&self) -> &'static str {
        "Wallet Error"
    }
    fn context(&self) -> Option<&HttpContext> {
        Some(&self.ctx)
    }
}

/// `Errors::wallet(...)`, available with this trait in scope.
pub trait WalletErrors {
    /// A [`WalletError`] for the call to `url` with `method`, and the status it got if any.
    fn wallet(
        url: impl Into<String>,
        method: impl Into<String>,
        http_code: Option<StatusCode>,
        reason: impl Into<String>,
        source: Option<AnyError>,
    ) -> Errors;
}

impl WalletErrors for Errors {
    fn wallet(
        url: impl Into<String>,
        method: impl Into<String>,
        http_code: Option<StatusCode>,
        reason: impl Into<String>,
        source: Option<AnyError>,
    ) -> Errors {
        let error = WalletError {
            ctx: Errors::build_ctx(http_code, url, method),
            reason: reason.into(),
        };
        Errors::domain(error).with_boxed_source(source)
    }
}
