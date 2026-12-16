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

//! Routes of the agent's editable config sections, under `{api}/keystore/live` (root only).

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use ymir_core::errors::AppResult;
use ymir_core::types::access::UserInfo;

use crate::http::LiveRoutes;
use crate::system::{ConfigSections, SectionEdit, SectionView};

/// The routes over a [`ConfigSections`].
#[derive(Clone)]
pub struct ConfigSectionsRouter {
    sections: Arc<ConfigSections>,
}

impl ConfigSectionsRouter {
    pub fn new(sections: ConfigSections) -> Self {
        Self {
            sections: Arc::new(sections),
        }
    }

    pub fn router(self) -> Router {
        Router::new()
            .route("/", get(Self::get_names))
            .route(
                LiveRoutes::SECTION,
                get(Self::get_section).put(Self::put_section),
            )
            .with_state(self)
    }

    async fn get_names(State(s): State<Self>, user: UserInfo) -> AppResult<Json<Vec<String>>> {
        Ok(Json(s.sections.names(&user)?))
    }

    async fn get_section(
        State(s): State<Self>,
        user: UserInfo,
        Path(section): Path<String>,
    ) -> AppResult<Json<SectionView>> {
        Ok(Json(s.sections.view(&user, &section).await?))
    }

    async fn put_section(
        State(s): State<Self>,
        user: UserInfo,
        Path(section): Path<String>,
        Json(edit): Json<SectionEdit>,
    ) -> AppResult<Json<SectionView>> {
        s.sections.edit(&user, &section, edit).await?;
        Ok(Json(s.sections.view(&user, &section).await?))
    }
}
