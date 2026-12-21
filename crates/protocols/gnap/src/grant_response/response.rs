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

use super::interact::InteractResponse;
use super::{Continuation, CredentialResponse, ErrorResponse, SubjectResponse};
use crate::access_token::{AccessToken, TokenManagement};
use serde::{Deserialize, Serialize};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_vc::types::VcTypeConfig;

/// RFC 9635 §3. Untagged: tried in order; `Error` first, as an error may also carry `continue`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum GrantResponse {
    Error(ErrorResponse),
    Approved(ApprovedResponse),
    Pending(PendingResponse),
    Processing(ProcessingResponse),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApprovedResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#continue: Option<Continuation>,
    #[serde(flatten)]
    pub kind: GrantResponseKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<SubjectResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PendingResponse {
    pub r#continue: Continuation,
    pub interact: InteractResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_id: Option<String>,
}

impl PendingResponse {
    /// The OID4VP request to present; GNAP4DS interaction always has one.
    pub fn oid4vp(&self) -> Outcome<String> {
        self.interact.oid4vp.clone().ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "The AS did not send the expected interaction (oid4vp)",
            )
        })
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProcessingResponse {
    pub r#continue: Continuation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_id: Option<String>,
}

/// Built once per AS response and never stored in bulk, so the large token variant is not boxed.
#[allow(clippy::large_enum_variant)]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum GrantResponseKind {
    AccessToken {
        access_token: AccessToken,
    },
    CredentialResponse {
        credential_response: CredentialResponse,
    },
}

impl GrantResponse {
    /// Waiting for the interaction (§3.3).
    pub fn pending(
        r#continue: Continuation,
        interact: InteractResponse,
        instance_id: Option<String>,
    ) -> Self {
        GrantResponse::Pending(PendingResponse {
            r#continue,
            interact,
            instance_id,
        })
    }

    /// Still being decided; the client continues later (§3.1).
    pub fn processing(r#continue: Continuation, instance_id: Option<String>) -> Self {
        GrantResponse::Processing(ProcessingResponse {
            r#continue,
            instance_id,
        })
    }

    /// An error: a bare code, or an [`ErrorResponse`] with description or `continue` (§3.6).
    pub fn error(error: impl Into<ErrorResponse>) -> Self {
        GrantResponse::Error(error.into())
    }

    /// Approved with an access token (§3.2.1), its lifetime and its management URI.
    pub fn token_issued(
        access_token: AccessToken,
        expires_in: u64,
        manage: TokenManagement,
        r#continue: Option<Continuation>,
    ) -> Self {
        let access_token = access_token.with_expires_in(expires_in).with_manage(manage);
        GrantResponse::Approved(ApprovedResponse {
            r#continue,
            kind: GrantResponseKind::AccessToken { access_token },
            subject: None,
            instance_id: None,
        })
    }

    /// Approved with the URI where the client gets its credentials (GNAP4DS).
    pub fn vc_approved(uri: impl Into<String>, credential_type_config: Vec<VcTypeConfig>) -> Self {
        let res = ApprovedResponse {
            r#continue: None,
            kind: GrantResponseKind::CredentialResponse {
                credential_response: CredentialResponse {
                    credential_uri: uri.into(),
                    credential_type_config,
                },
            },
            subject: None,
            instance_id: None,
        };

        GrantResponse::Approved(res)
    }
}
