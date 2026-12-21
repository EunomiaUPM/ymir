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

use serde::{Deserialize, Serialize};

use ymir_core::errors::Errors;

use super::{Continuation, ErrorCode};
use crate::errors::GnapErrors;

/// RFC 9635 §3.6.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ErrorResponse {
    pub error: ErrorValue,
    /// Only while the grant is still pending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#continue: Option<Continuation>,
}

impl From<ErrorCode> for ErrorResponse {
    fn from(code: ErrorCode) -> Self {
        Self::new(code)
    }
}

impl ErrorResponse {
    pub fn new(code: ErrorCode) -> Self {
        Self {
            error: ErrorValue::Code(code),
            r#continue: None,
        }
    }

    /// This refusal as an error with its code; the reason is its description, else the code.
    pub fn refusal(&self) -> Errors {
        let code = self.error.code().clone();
        let reason = match self.error.description() {
            Some(description) => format!("The AS refused the grant ({code}): {description}"),
            None => format!("The AS refused the grant ({code})"),
        };
        Errors::gnap(code, reason)
    }

    pub fn with_description(self, description: impl Into<String>) -> Self {
        let code = match self.error {
            ErrorValue::Code(code) | ErrorValue::Object { code, .. } => code,
        };
        let description = Some(description.into());
        Self {
            error: ErrorValue::Object { code, description },
            ..self
        }
    }
}

/// The bare code, or the code with a description.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum ErrorValue {
    Code(ErrorCode),
    Object {
        code: ErrorCode,
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
}

impl ErrorValue {
    pub fn code(&self) -> &ErrorCode {
        match self {
            Self::Code(code) | Self::Object { code, .. } => code,
        }
    }

    pub fn description(&self) -> Option<&str> {
        match self {
            Self::Code(_) => None,
            Self::Object { description, .. } => description.as_deref(),
        }
    }
}
