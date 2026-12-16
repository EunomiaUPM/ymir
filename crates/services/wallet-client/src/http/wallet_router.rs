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

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::Deserialize;
use ymir_core::errors::AppResult;
use ymir_crypto::dids::{DidBuilder, DidDocument, DidService};
use ymir_crypto::entities::{did, key};
use ymir_http::extract::Extract;
use ymir_vc::entities::vc;

use super::WalletRoutes;
use crate::WalletModuleTrait;
use crate::types::{DidSearch, Oid4vcUri, WalletInfo};

/// Body of `POST /key`.
#[derive(Deserialize)]
struct RegisterKeyReq {
    /// Private key, PEM; the wallet reads its type and curve from it.
    pem: String,
    alias: Option<String>,
}

/// Body of `POST /did`.
#[derive(Deserialize)]
struct RegisterDidReq {
    builder: DidBuilder,
    /// Ids of stored keys.
    keys_id: Vec<String>,
    alias: Option<String>,
    #[serde(default)]
    service: Option<Vec<DidService>>,
}

/// Serves the wallet module's API ([`WalletRoutes`]).
pub struct WalletRouter {
    holder: Arc<dyn WalletModuleTrait>,
}

impl WalletRouter {
    pub fn new(holder: Arc<dyn WalletModuleTrait>) -> Self {
        Self { holder }
    }

    /// The API of the wallet, for the agent's own console.
    pub fn internal(self) -> Router {
        Router::new()
            .route(WalletRoutes::IS_LINKED, get(Self::is_linked))
            .route(WalletRoutes::LINK, post(Self::link))
            .route(WalletRoutes::KEY, post(Self::register_key))
            .route(WalletRoutes::KEYS, get(Self::get_wallet_keys))
            .route(WalletRoutes::KEY_BY_ID, delete(Self::delete_key))
            .route(
                WalletRoutes::DID,
                get(Self::get_wallet_did).post(Self::register_did),
            )
            .route(WalletRoutes::DID_BY_ID, delete(Self::delete_did))
            .route(WalletRoutes::DID_DEFAULT, post(Self::set_default_did))
            .route(
                WalletRoutes::DID_KEY,
                post(Self::add_key_to_did).delete(Self::remove_key_from_did),
            )
            .route(WalletRoutes::DID_DEFAULT_KEY, post(Self::set_default_key))
            .route(
                WalletRoutes::CREDENTIAL_BY_ID,
                delete(Self::delete_credential),
            )
            .route(WalletRoutes::INFO, get(Self::get_wallet_info))
            .route(WalletRoutes::VCS, get(Self::get_wallet_credentials))
            .route(WalletRoutes::OID4VCI, post(Self::process_oid4vci))
            .route(WalletRoutes::OID4VP, post(Self::process_oid4vp))
            .with_state(self.holder)
    }

    /// The public `did:web` document (`/.well-known/did.json`), apart so it can be served on the
    /// public host.
    pub fn well_known(&self) -> Router {
        Router::new()
            .route(WalletRoutes::DID_DOC, get(Self::get_did_doc))
            .with_state(self.holder.clone())
    }

    async fn link(State(holder): State<Arc<dyn WalletModuleTrait>>) -> AppResult<()> {
        holder.link().await
    }

    async fn is_linked(State(holder): State<Arc<dyn WalletModuleTrait>>) -> AppResult {
        Ok(match holder.is_linked().await {
            true => StatusCode::OK.into_response(),
            false => StatusCode::NOT_FOUND.into_response(),
        })
    }

    async fn register_key(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        payload: Result<Json<RegisterKeyReq>, JsonRejection>,
    ) -> AppResult<StatusCode> {
        let req = Extract::payload(payload)?;
        holder.register_key(req.pem, req.alias).await?;
        Ok(StatusCode::CREATED)
    }

    async fn register_did(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        payload: Result<Json<RegisterDidReq>, JsonRejection>,
    ) -> AppResult<StatusCode> {
        let req = Extract::payload(payload)?;
        holder
            .register_did(req.builder, req.keys_id, req.alias, req.service)
            .await?;
        Ok(StatusCode::CREATED)
    }

    async fn delete_key(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        Path(id): Path<String>,
    ) -> AppResult<()> {
        holder.delete_key(&id).await
    }

    async fn delete_did(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        Path(id): Path<String>,
    ) -> AppResult<()> {
        holder.delete_did(DidSearch::Id(id)).await
    }

    async fn set_default_did(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        Path(id): Path<String>,
    ) -> AppResult<Json<did::Model>> {
        let model = holder.set_default_did(DidSearch::Id(id)).await?;
        Ok(Json(model))
    }

    async fn add_key_to_did(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        Path((id, key_id)): Path<(String, String)>,
    ) -> AppResult<Json<did::Model>> {
        let model = holder.add_key_to_did(DidSearch::Id(id), key_id).await?;
        Ok(Json(model))
    }

    async fn remove_key_from_did(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        Path((id, key_id)): Path<(String, String)>,
    ) -> AppResult<Json<did::Model>> {
        let model = holder
            .remove_key_from_did(DidSearch::Id(id), key_id)
            .await?;
        Ok(Json(model))
    }

    async fn set_default_key(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        Path((id, key_id)): Path<(String, String)>,
    ) -> AppResult<Json<did::Model>> {
        let model = holder.set_default_key(DidSearch::Id(id), key_id).await?;
        Ok(Json(model))
    }

    async fn delete_credential(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        Path(id): Path<String>,
    ) -> AppResult<()> {
        holder.delete_credential(&id).await
    }

    async fn process_oid4vci(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        payload: Result<Json<Oid4vcUri>, JsonRejection>,
    ) -> AppResult<()> {
        let payload = Extract::payload(payload)?;
        holder.process_oid4vci(payload).await
    }

    async fn process_oid4vp(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
        payload: Result<Json<Oid4vcUri>, JsonRejection>,
    ) -> AppResult<()> {
        let payload = Extract::payload(payload)?;
        holder.process_oid4vp(payload).await
    }

    async fn get_wallet_did(State(holder): State<Arc<dyn WalletModuleTrait>>) -> AppResult<String> {
        Ok(holder.get_wallet_did().await?)
    }

    async fn get_did_doc(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
    ) -> AppResult<Json<DidDocument>> {
        Ok(Json(holder.get_did_doc().await?))
    }

    async fn get_wallet_info(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
    ) -> AppResult<Json<WalletInfo>> {
        Ok(Json(holder.get_wallet_info().await?))
    }

    async fn get_wallet_credentials(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
    ) -> AppResult<Json<Vec<vc::Model>>> {
        Ok(Json(holder.get_wallet_credentials().await?))
    }

    async fn get_wallet_keys(
        State(holder): State<Arc<dyn WalletModuleTrait>>,
    ) -> AppResult<Json<Vec<key::Model>>> {
        Ok(Json(holder.get_wallet_keys().await?))
    }
}
