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

use std::backtrace::Backtrace;

use super::{ErrorClass, ErrorInfo, Errors, HttpContext};

/// Error defined outside ymir-core and carried by [`Errors::Domain`]; its `Display` is the reason.
pub trait DomainError: std::error::Error + Send + Sync + 'static {
    /// Kind of failure, from which the HTTP, GNAP and gRPC answers are derived.
    fn class(&self) -> ErrorClass;
    /// Numeric `error_code` of the [`ErrorInfo`].
    fn code(&self) -> u16;
    /// Short `message` of the [`ErrorInfo`].
    fn message(&self) -> &'static str;
    /// Body that replaces the [`ErrorInfo`] in an HTTP answer, for protocols with a fixed shape.
    fn body(&self) -> Option<serde_json::Value> {
        None
    }
    /// Remote call that failed, when the error comes from one; shown in the log.
    fn context(&self) -> Option<&HttpContext> {
        None
    }
    /// The same context, to complete it after creation (`with_method`, `with_http_code`).
    fn context_mut(&mut self) -> Option<&mut HttpContext> {
        None
    }
}

impl Errors {
    /// Wraps a [`DomainError`], computing its [`ErrorInfo`] once from the trait.
    pub fn domain(error: impl DomainError) -> Self {
        let info = ErrorInfo {
            message: error.message().to_string(),
            error_code: error.code(),
            status_code: error.class().status(),
            details: None,
            reasons: Vec::new(),
        };
        Errors::Domain {
            info: Box::new(info),
            reason: error.to_string(),
            error: Box::new(error),
            source: None,
            backtrace: Box::new(Backtrace::capture()),
        }
    }

    /// The carried [`DomainError`] as `E`, if this is one of that type.
    pub fn downcast<E: DomainError>(&self) -> Option<&E> {
        match self {
            Errors::Domain { error, .. } => {
                let error: &(dyn std::error::Error + 'static) = error.as_ref();
                error.downcast_ref::<E>()
            }
            _ => None,
        }
    }

    /// Whether this carries a [`DomainError`] of type `E`.
    pub fn is<E: DomainError>(&self) -> bool {
        self.downcast::<E>().is_some()
    }

    /// The carried [`DomainError`], if any.
    pub fn domain_error(&self) -> Option<&dyn DomainError> {
        match self {
            Errors::Domain { error, .. } => Some(error.as_ref()),
            _ => None,
        }
    }
}
