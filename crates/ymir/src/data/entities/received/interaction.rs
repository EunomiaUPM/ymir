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
use crate::types::gnap::access_token::BoundToken;
use crate::types::gnap::grant_response::interact::InteractResponse;
use crate::types::gnap::grant_response::{
    Continuation, GrantResponse, PendingResponse, ProcessingResponse,
};
use crate::types::keys::DbKeySource;
use base64::Engine;
use chrono::{DateTime, Utc};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng;
use rand::distributions::Alphanumeric;
use sea_orm::ActiveValue;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha384, Sha512};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "recv_interactions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: String, // RANDOM
    pub grant_id: String, // REQUEST
    #[sea_orm(column_type = "JsonBinary")]
    pub start: Vec<InteractStart>, // RESPONSE
    pub method: FinishMethod,       // RESPONSE
    pub callback_uri: String,       // RESPONSE
    pub key_source: DbKeySource,    // RESPONSE
    pub client_nonce: String,       // RESPONSE
    pub hash_method: HashMethod,    // RESPONSE
    pub hints: Option<String>,      // RESPONSE
    pub continuation_endpoint: String,  // RESPONSE
    pub continuation_id: String,        // RESPONSE
    pub continuation_token: String,     // RESPONSE
    pub continuation_wait: Option<i64>, // RESPONSE
    pub as_nonce: String,           // RANDOM
    pub interact_ref: String,       // RANDOM
    pub hash: String,               // RANDOM
    pub created_at: DateTime<Utc>,  // DEFAULT
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub grant_id: String,                // REQUEST
    pub start: Vec<InteractStart>,       // REQUEST
    pub method: FinishMethod,            // REQUEST
    pub callback_uri: String,            // REQUEST
    pub key_source: DbKeySource,         // REQUEST
    pub client_nonce: String,            // REQUEST
    pub hash_method: Option<HashMethod>, // REQUEST
    pub hints: Option<String>,           // REQUEST
    pub grant_endpoint: String,          // REQUEST
    pub continuation_endpoint: String,       // RESPONSE
    /// Kept when the grant already has one, so its continuation URI does not change.
    pub continuation_id: Option<String>,     // RESPONSE
    pub continuation_token: String,          // RESPONSE
    pub continuation_wait: Option<i64>,      // RESPONSE
}

impl IntoOverwriteActive<ActiveModel> for Plan {
    fn into_active(self) -> ActiveModel {
        let as_nonce: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(36)
            .map(char::from)
            .collect();
        let interact_ref: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(16)
            .map(char::from)
            .collect();
        let continuation_id: String = self.continuation_id.unwrap_or_else(|| {
            rand::thread_rng()
                .sample_iter(&Alphanumeric)
                .take(12)
                .map(char::from)
                .collect()
        });

        let hash_method = self.hash_method.unwrap_or(HashMethod::Sha256);

        let hash_input = format!(
            "{}\n{}\n{}\n{}",
            self.client_nonce, as_nonce, interact_ref, self.grant_endpoint
        );

        let hash_result = match &hash_method {
            HashMethod::Sha256 => {
                let mut h = Sha256::new();
                h.update(hash_input.as_bytes());
                h.finalize().to_vec()
            }
            HashMethod::Sha384 => {
                let mut h = Sha384::new();
                h.update(hash_input.as_bytes());
                h.finalize().to_vec()
            }
            HashMethod::Sha512 => {
                let mut h = Sha512::new();
                h.update(hash_input.as_bytes());
                h.finalize().to_vec()
            }
            _ => unreachable!(),
        };

        let cont_endpoint = format!("{}/{}", self.continuation_endpoint, continuation_id);

        let hash = URL_SAFE_NO_PAD.encode(hash_result);

        ActiveModel {
            id: ActiveValue::Set(uuid::Uuid::new_v4().to_string()),
            grant_id: ActiveValue::Set(self.grant_id),
            start: ActiveValue::Set(self.start),
            method: ActiveValue::Set(self.method),
            callback_uri: ActiveValue::Set(self.callback_uri),
            key_source: ActiveValue::Set(self.key_source),
            client_nonce: ActiveValue::Set(self.client_nonce),
            hash_method: ActiveValue::Set(hash_method),
            hints: ActiveValue::Set(self.hints),
            continuation_endpoint: ActiveValue::Set(cont_endpoint),
            continuation_id: ActiveValue::Set(continuation_id),
            continuation_token: ActiveValue::Set(self.continuation_token),
            continuation_wait: ActiveValue::Set(self.continuation_wait),
            as_nonce: ActiveValue::Set(as_nonce),
            interact_ref: ActiveValue::Set(interact_ref),
            hash: ActiveValue::Set(hash),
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
            key_source: ActiveValue::Set(self.key_source),
            client_nonce: ActiveValue::Set(self.client_nonce),
            hash_method: ActiveValue::Set(self.hash_method),
            hints: ActiveValue::Set(self.hints),
            continuation_endpoint: ActiveValue::Set(self.continuation_endpoint),
            continuation_id: ActiveValue::Set(self.continuation_id),
            continuation_token: ActiveValue::Set(self.continuation_token),
            continuation_wait: ActiveValue::Set(self.continuation_wait),
            as_nonce: ActiveValue::Set(self.as_nonce),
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
    /// The answer to a grant that waits for a presentation at `uri` (OID4VP).
    pub fn pending_response(&self, uri: impl Into<String>) -> GrantResponse {
        // BY DEFAULT IN THIS USE CASE, VERIFICATION IS DONE THROUGH OID4VC, THAT IS WHY THE REST REMAIN AS NONE
        GrantResponse::Pending(PendingResponse {
            r#continue: self.continuation(),
            interact: InteractResponse {
                oid4vp: Some(uri.into()),
                redirect: None,
                app: None,
                user_code: None,
                user_code_uri: None,
                finish: Some(self.as_nonce.clone()),
                expires_in: None,
            },
            instance_id: Some(self.grant_id.clone()),
        })
    }

    /// The answer to a grant still being processed.
    pub fn processing_response(&self) -> GrantResponse {
        GrantResponse::Processing(ProcessingResponse {
            r#continue: self.continuation(),
            instance_id: Some(self.grant_id.clone()),
        })
    }

    fn continuation(&self) -> Continuation {
        Continuation {
            uri: self.continuation_endpoint.clone(),
            wait: None,
            access_token: BoundToken::new(self.continuation_token.clone()),
        }
    }
}
