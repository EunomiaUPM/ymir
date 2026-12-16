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

use std::backtrace::{Backtrace, BacktraceStatus};

use http::StatusCode;
use tracing::error;

use super::{AnyError, BadFormat, ErrorInfo, Errors, HttpContext, MissingAction, PetitionFailure};

impl Errors {
    /// Sets the `details` of the [`ErrorInfo`].
    pub fn with_details<S: Into<String>>(mut self, details: S) -> Self {
        self.base_mut().info.details = Some(details.into());
        self
    }

    /// Sets the underlying error that caused this one.
    pub fn with_source(self, error: impl std::error::Error + Send + Sync + 'static) -> Self {
        self.with_boxed_source(Some(Box::new(error)))
    }

    /// Sets the underlying error, already boxed; `None` leaves the error as it is.
    pub fn with_boxed_source(mut self, error: Option<AnyError>) -> Self {
        if let Some(error) = error {
            self.base_mut().source = Some(error);
        }
        self
    }

    /// Sets the HTTP method of the request context, if the error has one.
    pub fn with_method<S: Into<String>>(mut self, method: S) -> Self {
        if let Some(ctx) = self.context_mut() {
            ctx.method = method.into();
        }
        self
    }

    /// Sets the HTTP status the remote call answered, if the error has a request context.
    pub fn with_http_code(self, code: StatusCode) -> Self {
        self.with_http_code_opt(Some(code))
    }

    /// Sets the HTTP status the remote call answered, if there is one.
    pub fn with_http_code_opt(mut self, code: Option<StatusCode>) -> Self {
        if let Some(ctx) = self.context_mut() {
            ctx.http_code = code;
        }
        self
    }

    fn context_mut(&mut self) -> Option<&mut HttpContext> {
        match self {
            Errors::PetitionError { ctx, .. } => Some(ctx),
            Errors::Domain { error, .. } => error.context_mut(),
            _ => None,
        }
    }

    /// The answer for the client: message, codes and details.
    pub fn info(&self) -> &ErrorInfo {
        &self.base().info
    }

    /// Why it failed.
    pub fn reason(&self) -> &str {
        &self.base().reason
    }

    /// The request context, for petition errors and domain errors that carry one.
    fn http_context(&self) -> Option<&HttpContext> {
        match self {
            Errors::PetitionError { ctx, .. } => Some(ctx),
            Errors::Domain { error, .. } => error.context(),
            _ => None,
        }
    }

    /// URL of the failed request.
    pub fn url(&self) -> Option<&str> {
        self.http_context().map(|ctx| ctx.url.as_str())
    }

    /// HTTP method of the failed request.
    pub fn method(&self) -> Option<&str> {
        self.http_context().map(|ctx| ctx.method.as_str())
    }

    /// HTTP status the remote call answered, when it answered.
    pub fn http_code(&self) -> Option<StatusCode> {
        self.http_context().and_then(|ctx| ctx.http_code)
    }

    /// How the petition failed.
    pub fn failure(&self) -> Option<&PetitionFailure> {
        match self {
            Errors::PetitionError { failure, .. } => Some(failure),
            _ => None,
        }
    }

    /// The step that has to happen first.
    pub fn action(&self) -> Option<&MissingAction> {
        match self {
            Errors::MissingActionError { action, .. } => Some(action),
            _ => None,
        }
    }

    /// Id of the resource that was not found.
    pub fn resource_id(&self) -> Option<&str> {
        match self {
            Errors::MissingResourceError { resource_id, .. } => Some(resource_id),
            _ => None,
        }
    }

    /// File path of a read or write error.
    pub fn path(&self) -> Option<&str> {
        match self {
            Errors::ReadError { path, .. } | Errors::WriteError { path, .. } => Some(path),
            _ => None,
        }
    }

    /// The backtrace, when `RUST_BACKTRACE` captured one.
    pub fn backtrace(&self) -> Option<&Backtrace> {
        let backtrace = self.base().backtrace.as_ref();
        (backtrace.status() == BacktraceStatus::Captured).then_some(backtrace)
    }

    /// Writes the error to the log, one line per field it has.
    pub fn log(&self) {
        let mut lines = vec![format!("Error occurred: {self}")];
        lines.extend(self.url().map(|url| format!("Url: {url}")));
        lines.extend(self.method().map(|method| format!("Method: {method}")));
        lines.extend(self.http_code().map(|code| format!("Http Code: {code}")));
        lines.extend(self.failure().map(|failure| format!("Failure: {failure}")));
        lines.extend(self.action().map(|action| format!("Action: {action}")));
        lines.extend(self.resource_id().map(|id| format!("Resource ID: {id}")));
        lines.extend(self.path().map(|path| format!("Path: {path}")));
        lines.push(format!("Reason: {}", self.reason()));
        lines.extend(
            self.base()
                .source
                .as_ref()
                .map(|source| format!("Source: {source:#}")),
        );
        lines.extend(self.backtrace().map(|backtrace| backtrace.to_string()));
        error!("{}", lines.join("\n"));
    }
}

// ===== Conversions ===============================================================================

/// Text that does not read as JSON, received or not: `format` (4100). Internal data that fails to
/// read is `parse`, written by hand where it happens.
impl From<serde_json::Error> for Errors {
    fn from(e: serde_json::Error) -> Self {
        Errors::format(BadFormat::Unknown, e.to_string()).with_source(e)
    }
}

impl From<urn::Error> for Errors {
    fn from(e: urn::Error) -> Self {
        Errors::format(BadFormat::Unknown, e.to_string()).with_source(e)
    }
}
