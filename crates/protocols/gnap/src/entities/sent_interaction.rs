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

use crate::grant_request::interact::{
    FinishCallback, FinishMethod, HashMethod, InteractRequest, InteractStart,
};
use crate::grant_response::{Continuation, PendingResponse};
use chrono::{DateTime, Utc};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use ymir_core::utils::create_opaque_token;

/// The interaction of a grant this participant asked for, as client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "sea-orm",
    derive(DeriveEntityModel),
    sea_orm(table_name = "sent_interactions")
)]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub id: String,
    pub grant_id: String,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub start: Vec<InteractStart>,
    pub method: FinishMethod,
    pub callback_uri: String,
    pub client_nonce: String,
    pub hash_method: HashMethod,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub hints: Option<Value>,
    /// Set when the AS answers.
    pub continuation_endpoint: Option<String>,
    /// Set when the AS answers.
    pub continuation_token: Option<String>,
    /// Set when the AS answers.
    pub continuation_wait: Option<i64>,
    /// Set when the AS answers.
    pub as_nonce: Option<String>,
    /// Set when the AS answers: where the wallet presents.
    pub oidc_vp_uri: Option<String>,
    /// Set when the interaction finishes.
    pub interact_ref: Option<String>,
    /// Set when the interaction finishes.
    pub hash: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub grant_id: String,
    pub start: Vec<InteractStart>,
    pub method: FinishMethod,
    pub callback_uri: String,
    /// `sha-256` when absent.
    pub hash_method: Option<HashMethod>,
    pub hints: Option<Value>,
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            grant_id: plan.grant_id,
            start: plan.start,
            method: plan.method,
            callback_uri: plan.callback_uri,
            client_nonce: create_opaque_token(),
            hash_method: plan.hash_method.unwrap_or(HashMethod::Sha256),
            hints: plan.hints,
            continuation_endpoint: None,
            continuation_token: None,
            continuation_wait: None,
            as_nonce: None,
            oidc_vp_uri: None,
            interact_ref: None,
            hash: None,
            created_at: Utc::now(),
        }
    }
}

impl Model {
    /// The `interact` block of a grant request, from this interaction.
    pub fn interact_request(&self) -> InteractRequest {
        let finish = FinishCallback {
            method: self.method.clone(),
            uri: Some(self.callback_uri.to_string()),
            nonce: self.client_nonce.clone(),
            hash_method: Some(self.hash_method.clone()),
        };
        InteractRequest {
            start: self.start.clone(),
            finish: Some(finish),
            hints: self.hints.clone(),
        }
    }

    /// Keeps where and with which token to continue the grant.
    pub fn apply_continuation(&mut self, continuation: &Continuation) {
        self.continuation_token = Some(continuation.access_token.value.clone());
        self.continuation_endpoint = Some(continuation.uri.clone());
        self.continuation_wait = continuation.wait.map(|secs| secs as i64);
    }

    /// Keeps what a pending answer asks of the client: the AS nonce, the OID4VP request and how
    /// to continue.
    pub fn apply_pending(&mut self, pending: &PendingResponse) {
        self.as_nonce = pending.interact.finish.clone();
        self.oidc_vp_uri = pending.interact.oid4vp.clone();
        self.apply_continuation(&pending.r#continue);
    }
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}
