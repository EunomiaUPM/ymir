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

use super::access::{AccessTokenRequest, ResourceAccess};
use super::client::Client;
use super::grant_request_kind::GrantRequestKind;
use super::interact::InteractRequest;
use super::subject::SubjectRequest;
// `interact` comes from the stored interaction: `interaction::Model::interact_request`.
use crate::types::gnap::grant_request::credential_request::AccessCredentialRequest;
use crate::types::vcs::VcTypeConfig;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GrantRequest {
    #[serde(flatten)]
    pub kind: GrantRequestKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<SubjectRequest>,
    pub client: Client,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interact: Option<InteractRequest>,
}

impl GrantRequest {
    // pub fn new_vc(client: Client, vc_type: Vec<VcTypeConfig>, model: &interaction::Model) -> Self {
    //     let credential_request = AccessCredentialRequest {
    //         credential_configurations: vc_type,
    //         label: None,
    //     };
    //
    //     Self {
    //         kind: GrantRequestKind::CredentialRequest { credential_request },
    //         subject: None,
    //         client,
    //         user: None,
    //         interact: Some(InteractRequest::new(model.clone())),
    //     }
    // }
    pub fn new_vc(client: Client, vc_type: Vec<VcTypeConfig>, interact: InteractRequest) -> Self {
        let credential_request = AccessCredentialRequest {
            credential_configurations: vc_type,
            label: None,
        };

        Self {
            kind: GrantRequestKind::CredentialRequest { credential_request },
            subject: None,
            client,
            user: None,
            interact: Some(interact),
        }
    }

    // pub fn new_token(
    //     client: Client,
    //     access: Vec<ResourceAccess>,
    //     model: &interaction::Model,
    // ) -> Self {
    //     let access_token = AccessTokenRequest {
    //         access,
    //         label: None,
    //         flags: None,
    //     };
    //
    //     Self {
    //         kind: GrantRequestKind::AccessToken { access_token },
    //         subject: None,
    //         client,
    //         user: None,
    //         interact: Some(InteractRequest::new(model.clone())),
    //     }
    // }
    pub fn new_token(
        client: Client,
        access: Vec<ResourceAccess>,
        interact: InteractRequest,
    ) -> Self {
        let access_token = AccessTokenRequest {
            access,
            label: None,
            flags: None,
        };

        Self {
            kind: GrantRequestKind::AccessToken { access_token },
            subject: None,
            client,
            user: None,
            interact: Some(interact),
        }
    }
}
