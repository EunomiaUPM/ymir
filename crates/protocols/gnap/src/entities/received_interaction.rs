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

use crate::finish::InteractionSecrets;
use crate::grant_request::interact::{FinishMethod, HashMethod, InteractStart};
use crate::grant_response::interact::InteractResponse;
use crate::grant_response::{Continuation, GrantResponse};
use chrono::{DateTime, Utc};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use ymir_core::utils::create_opaque_token;
use ymir_crypto::keys::KeyMaterial;

/// The interaction of a grant this participant received, as AS.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "sea-orm",
    derive(DeriveEntityModel),
    sea_orm(table_name = "received_interactions")
)]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub id: String,
    pub grant_id: String,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub start: Vec<InteractStart>,
    pub method: FinishMethod,
    pub callback_uri: String,
    pub key_source: KeyMaterial,
    pub client_nonce: String,
    pub hash_method: HashMethod,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub hints: Option<Value>,
    pub continuation_endpoint: String,
    pub continuation_id: String,
    pub continuation_token: String,
    pub continuation_wait: Option<i64>,
    pub as_nonce: String,
    pub interact_ref: String,
    pub hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub grant_id: String,
    pub start: Vec<InteractStart>,
    pub method: FinishMethod,
    pub callback_uri: String,
    pub key_source: KeyMaterial,
    pub client_nonce: String,
    pub hash_method: HashMethod,
    pub hints: Option<Value>,
    /// `as_nonce`, `interact_ref` and the hash, from the gatekeeper.
    pub secrets: InteractionSecrets,
    pub continuation_endpoint: String,
    /// Kept when the grant already has one, so its continuation URI does not change.
    pub continuation_id: Option<String>,
    pub continuation_token: String,
    pub continuation_wait: Option<i64>,
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        let continuation_id = plan.continuation_id.unwrap_or_else(create_opaque_token);
        Self {
            id: Uuid::new_v4().to_string(),
            grant_id: plan.grant_id,
            start: plan.start,
            method: plan.method,
            callback_uri: plan.callback_uri,
            key_source: plan.key_source,
            client_nonce: plan.client_nonce,
            hash_method: plan.hash_method,
            hints: plan.hints,
            continuation_endpoint: format!("{}/{continuation_id}", plan.continuation_endpoint),
            continuation_id,
            continuation_token: plan.continuation_token,
            continuation_wait: plan.continuation_wait,
            as_nonce: plan.secrets.as_nonce,
            interact_ref: plan.secrets.interact_ref,
            hash: plan.secrets.hash,
            created_at: Utc::now(),
        }
    }
}

impl Model {
    /// The answer to a grant that waits for a presentation at `uri` (OpenID4VP).
    pub fn pending_response(&self, uri: impl Into<String>) -> GrantResponse {
        let interact = InteractResponse::oid4vp(uri, self.as_nonce.clone());
        GrantResponse::pending(self.continuation(), interact, Some(self.grant_id.clone()))
    }

    /// The answer to a grant still being processed.
    pub fn processing_response(&self) -> GrantResponse {
        GrantResponse::processing(self.continuation(), Some(self.grant_id.clone()))
    }

    fn continuation(&self) -> Continuation {
        Continuation::new(
            self.continuation_endpoint.clone(),
            self.continuation_token.clone(),
        )
    }
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}
