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

use crate::verification::{
    AuthorizationRequest, DIRECT_POST, RequestReference, VerificationStatus,
};
use chrono::{DateTime, Utc};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use ymir_core::errors::Outcome;

/// An OpenID4VP request this participant answers, as holder; by reference, only `client_id` and
/// `request_uri` are known until the Request Object is fetched, and the rest stays empty.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "sea-orm",
    derive(DeriveEntityModel),
    sea_orm(table_name = "sent_verifications")
)]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub id: String,
    pub grant_id: String,
    pub uri: String,
    pub scheme: String,
    pub response_type: String,
    pub client_id: String,
    pub response_mode: String,
    /// Where the Request Object is, for a request by reference.
    pub request_uri: String,
    /// The Client Identifier Prefix (`decentralized_identifier`, `redirect_uri`…).
    pub client_id_prefix: String,
    pub nonce: String,
    pub response_uri: String,
    pub status: VerificationStatus,
    pub created_at: DateTime<Utc>,
    /// Set when the wallet answers.
    pub ended_at: Option<DateTime<Utc>>,
    /// Set when the wallet refuses: why, as it reported it.
    pub reason: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub grant_id: String,
    pub uri: String,
    pub scheme: String,
    pub response_type: String,
    pub client_id: String,
    pub response_mode: String,
    pub request_uri: String,
    pub client_id_prefix: String,
    pub nonce: String,
    pub response_uri: String,
}

impl Plan {
    /// The OpenID4VP 1.0 request at `uri`, by value or by reference.
    pub fn from_uri(grant_id: &str, uri: &str) -> Outcome<Plan> {
        let base = |client_id: String| Plan {
            grant_id: grant_id.to_string(),
            uri: uri.to_string(),
            scheme: "openid4vp".to_string(),
            response_type: String::new(),
            client_id_prefix: client_id_prefix(&client_id),
            client_id,
            response_mode: String::new(),
            request_uri: String::new(),
            nonce: String::new(),
            response_uri: String::new(),
        };

        if let Some(reference) = RequestReference::parse(uri)? {
            return Ok(Plan {
                request_uri: reference.request_uri,
                ..base(reference.client_id)
            });
        }
        let request = AuthorizationRequest::parse(uri)?;
        Ok(Plan {
            response_type: "vp_token".to_string(),
            response_mode: DIRECT_POST.to_string(),
            nonce: request.nonce,
            response_uri: request.response_uri,
            ..base(request.client_id)
        })
    }
}

/// The Client Identifier Prefix of OpenID4VP 1.0 (`decentralized_identifier`, `redirect_uri`…).
fn client_id_prefix(client_id: &str) -> String {
    client_id
        .split_once(':')
        .map(|(prefix, _)| prefix.to_string())
        .unwrap_or_default()
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            grant_id: plan.grant_id,
            uri: plan.uri,
            scheme: plan.scheme,
            response_type: plan.response_type,
            client_id: plan.client_id,
            response_mode: plan.response_mode,
            request_uri: plan.request_uri,
            client_id_prefix: plan.client_id_prefix,
            nonce: plan.nonce,
            response_uri: plan.response_uri,
            status: VerificationStatus::Pending,
            created_at: Utc::now(),
            ended_at: None,
            reason: None,
        }
    }
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}
