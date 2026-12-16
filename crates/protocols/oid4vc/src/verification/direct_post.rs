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

use serde::{Deserialize, Serialize};
use ymir_core::errors::Errors;

use crate::errors::{AuthorizationErrorCode, AuthorizationErrors};

/// The wallet's `direct_post` (OpenID4VP 1.0 §8.2): a presentation or a refusal, by its fields.
#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum DirectPostPayload {
    Presentation {
        vp_token: String,
    },
    Refusal {
        error: AuthorizationErrorCode,
        #[serde(default)]
        error_description: Option<String>,
    },
}

impl DirectPostPayload {
    /// The presentation's `vp_token`; `None` when the wallet refused.
    pub fn vp_token(&self) -> Option<&str> {
        match self {
            Self::Presentation { vp_token } => Some(vp_token),
            Self::Refusal { .. } => None,
        }
    }

    /// The wallet's refusal as an error (an [`AuthorizationError`](crate::errors::AuthorizationError));
    /// `None` when it presented.
    pub fn refusal(&self) -> Option<Errors> {
        let Self::Refusal {
            error,
            error_description,
        } = self
        else {
            return None;
        };
        Some(Errors::wallet_refusal(
            error.clone(),
            error_description.clone(),
        ))
    }
}

/// The response URI's `200 OK` to a post (§8.2): where the wallet sends the user next.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct DirectPostResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
}

impl DirectPostResponse {
    pub fn new(redirect_uri: Option<String>) -> Self {
        Self { redirect_uri }
    }
}
