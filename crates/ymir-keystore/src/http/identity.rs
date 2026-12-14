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

//! Routes of the agent's certificate, under `{api}/keystore/identity` (root only).

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use ymir_core::errors::AppResult;
use ymir_core::types::access::UserInfo;

use crate::system::{CertificateInfo, CertificateUpload, IdentityStore};

/// The certificate routes over an [`IdentityStore`].
#[derive(Clone)]
pub struct IdentityRouter {
    store: IdentityStore,
}

impl IdentityRouter {
    pub fn new(store: IdentityStore) -> Self {
        Self { store }
    }

    pub fn router(self) -> Router {
        Router::new()
            .route("/certificate", get(Self::get_cert).put(Self::put_cert))
            .route("/certificate/keep-test", post(Self::keep))
            .with_state(self)
    }

    async fn get_cert(State(s): State<Self>, user: UserInfo) -> AppResult<Json<CertificateInfo>> {
        Ok(Json(s.store.info(&user).await?))
    }

    async fn put_cert(
        State(s): State<Self>,
        user: UserInfo,
        Json(upload): Json<CertificateUpload>,
    ) -> AppResult<Json<CertificateInfo>> {
        Ok(Json(s.store.replace(&user, upload).await?))
    }

    async fn keep(State(s): State<Self>, user: UserInfo) -> AppResult<Json<CertificateInfo>> {
        Ok(Json(s.store.keep_test(&user).await?))
    }
}
