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

use super::Continuation;
use super::credential_response::CredentialResponse;
use super::error_code::ErrorCode;
use super::interact::InteractResponse;
use super::subject::SubjectResponse;
// Pending and processing answers are built from the stored interaction:
// `interaction::Model::{pending_response, processing_response}` (ymir::data).
use crate::types::gnap::access_token::{AccessToken, TokenManagement};
use crate::types::vcs::VcTypeConfig;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum GrantResponse {
    Approved(ApprovedResponse),
    Pending(PendingResponse),
    Processing(ProcessingResponse),
    Error(ErrorResponse),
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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProcessingResponse {
    pub r#continue: Continuation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ErrorResponse {
    pub error: ErrorCode,
}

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
    // pub fn token_issued(
    //     token: impl Into<String>,
    //     model: &resource_req::Model,
    //     expires_in: u64,
    //     manage: TokenManagement,
    //     r#continue: Option<Continuation>,
    // ) -> Self {
    //     let access_token = AccessToken::new(token, model.clone())
    //         .with_expires_in(expires_in)
    //         .with_manage(manage);
    //     GrantResponse::Approved(ApprovedResponse {
    //         r#continue,
    //         kind: GrantResponseKind::AccessToken { access_token },
    //         subject: None,
    //         instance_id: None,
    //     })
    // }
    pub fn token_issued(
        access_token: AccessToken,
        expires_in: u64,
        manage: TokenManagement,
        r#continue: Option<Continuation>,
    ) -> Self {
        let access_token = access_token
            .with_expires_in(expires_in)
            .with_manage(manage);
        GrantResponse::Approved(ApprovedResponse {
            r#continue,
            kind: GrantResponseKind::AccessToken { access_token },
            subject: None,
            instance_id: None,
        })
    }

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

    // pub fn pending(uri: impl Into<String>, model: &interaction::Model) -> Self {
    //     // BY DEFAULT IN THIS USE CASE, VERIFICATION IS DONE THROUGH OID4VC, THAT IS WHY THE REST REMAIN AS NONE
    //     GrantResponse::Pending(PendingResponse {
    //         r#continue: Continuation {
    //             uri: model.continuation_endpoint.clone(),
    //             wait: None,
    //             access_token: BoundToken::new(model.continuation_token.clone()),
    //         },
    //         interact: InteractResponse {
    //             oid4vp: Some(uri.into()),
    //             redirect: None,
    //             app: None,
    //             user_code: None,
    //             user_code_uri: None,
    //             finish: Some(model.as_nonce.clone()),
    //             expires_in: None,
    //         },
    //         instance_id: Some(model.grant_id.clone()),
    //     })
    // }

    // pub fn processing(model: &interaction::Model) -> Self {
    //     GrantResponse::Processing(ProcessingResponse {
    //         r#continue: Continuation {
    //             uri: model.continuation_endpoint.clone(),
    //             wait: None,
    //             access_token: BoundToken::new(model.continuation_token.clone()),
    //         },
    //         instance_id: Some(model.grant_id.clone()),
    //     })
    // }
    //
    // pub fn error(code: ErrorCode) -> Self {
    //     Self {
    //         r#continue: None,
    //         access_token: None,
    //         credential_response: None,
    //         interact: None,
    //         subject: None,
    //         instance_id: None,
    //         error: Some(code),
    //     }
    // }
}
