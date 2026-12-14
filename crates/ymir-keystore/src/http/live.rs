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

//! Routes of the agent's runtime config, under `{api}/keystore/live` (root only).

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ymir_core::errors::AppResult;
use ymir_core::types::access::UserInfo;

use crate::system::{LiveConfig, LiveConfigEdit, LiveConfigView};

/// The runtime config routes over a [`LiveConfig`].
pub struct LiveConfigRouter<T: 'static> {
    live: LiveConfig<T>,
}

impl<T: 'static> Clone for LiveConfigRouter<T> {
    fn clone(&self) -> Self {
        Self { live: self.live.clone() }
    }
}

impl<T> LiveConfigRouter<T>
where
    T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
{
    pub fn new(live: LiveConfig<T>) -> Self {
        Self { live }
    }

    pub fn router(self) -> Router {
        Router::new()
            .route("/", get(Self::get_live).put(Self::put_live))
            .with_state(self)
    }

    async fn get_live(State(s): State<Self>, user: UserInfo) -> AppResult<Json<LiveConfigView<T>>> {
        Ok(Json(s.live.view(&user).await?))
    }

    async fn put_live(
        State(s): State<Self>,
        user: UserInfo,
        Json(edit): Json<LiveConfigEdit<T>>,
    ) -> AppResult<Json<LiveConfigView<T>>> {
        s.live.edit(&user, edit).await?;
        Ok(Json(s.live.view(&user).await?))
    }
}
