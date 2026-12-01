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

use crate::services::repo::postgres::IntoOverwriteActive;
use crate::types::gnap::grant_request::interact::{FinishMethod, HashMethod, InteractStart};
use crate::types::gnap::grant_request::interact::{FinishCallback, InteractRequest};
use chrono::{DateTime, Utc};
use rand::Rng;
use rand::distributions::Alphanumeric;
use sea_orm::ActiveValue;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "sent_interactions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: String, // RANDOM
    pub grant_id: String, // REQUEST
    #[sea_orm(column_type = "JsonBinary")]
    pub start: Vec<InteractStart>, // REQUEST
    pub method: FinishMethod,              // REQUEST
    pub callback_uri: String,              // REQUEST
    pub client_nonce: String,              // RANDOM
    pub hash_method: HashMethod,           // REQUEST
    pub hints: Option<String>,             // REQUEST
    pub continuation_endpoint: Option<String>, // RESPONSE
    pub continuation_token: Option<String>,    // RESPONSE
    pub continuation_wait: Option<i64>,        // RESPONSE
    pub as_nonce: Option<String>,          // RESPONSE
    pub oidc_vp_uri: Option<String>,       // RESPONSE
    pub interact_ref: Option<String>,      // POST-RESPONSE
    pub hash: Option<String>,              // POST-RESPONSE
    pub created_at: DateTime<Utc>,         // DEFAULT
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub grant_id: String,                // REQUEST
    pub start: Vec<InteractStart>,       // REQUEST
    pub method: FinishMethod,            // REQUEST
    pub callback_uri: String,            // REQUEST
    pub hash_method: Option<HashMethod>, // REQUEST
    pub hints: Option<String>,           // REQUEST
}

impl IntoOverwriteActive<ActiveModel> for Plan {
    fn into_active(self) -> ActiveModel {
        let nonce: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(36)
            .map(char::from)
            .collect();
        let hash_method = self.hash_method.unwrap_or(HashMethod::Sha256);
        ActiveModel {
            id: ActiveValue::Set(uuid::Uuid::new_v4().to_string()),
            grant_id: ActiveValue::Set(self.grant_id),
            start: ActiveValue::Set(self.start),
            method: ActiveValue::Set(self.method),
            callback_uri: ActiveValue::Set(self.callback_uri),
            client_nonce: ActiveValue::Set(nonce),
            hash_method: ActiveValue::Set(hash_method),
            hints: ActiveValue::Set(self.hints),
            continuation_endpoint: ActiveValue::Set(None),
            continuation_token: ActiveValue::Set(None),
            continuation_wait: ActiveValue::Set(None),
            as_nonce: ActiveValue::Set(None),
            oidc_vp_uri: ActiveValue::Set(None),
            interact_ref: ActiveValue::Set(None),
            hash: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now()),
        }
    }
}

impl IntoOverwriteActive<ActiveModel> for Model {
    fn into_active(self) -> ActiveModel {
        ActiveModel {
            id: ActiveValue::Set(self.id),
            grant_id: ActiveValue::Set(self.grant_id),
            start: ActiveValue::Set(self.start),
            method: ActiveValue::Set(self.method),
            callback_uri: ActiveValue::Set(self.callback_uri),
            client_nonce: ActiveValue::Set(self.client_nonce),
            hash_method: ActiveValue::Set(self.hash_method),
            hints: ActiveValue::Set(self.hints),
            continuation_endpoint: ActiveValue::Set(self.continuation_endpoint),
            continuation_token: ActiveValue::Set(self.continuation_token),
            continuation_wait: ActiveValue::Set(self.continuation_wait),
            as_nonce: ActiveValue::Set(self.as_nonce),
            oidc_vp_uri: ActiveValue::Set(self.oidc_vp_uri),
            interact_ref: ActiveValue::Set(self.interact_ref),
            hash: ActiveValue::Set(self.hash),
            created_at: ActiveValue::Set(self.created_at),
        }
    }
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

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
}
