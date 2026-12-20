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

//! Who is signed in, for the consoles of the agents.

use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use ymir_core::types::access::{RoleTrait, UserInfo};

/// Paths of [`SessionRouter`].
pub struct SessionRoutes;

impl SessionRoutes {
    /// Who the signed-in user is.
    pub const ME: &str = "/me";
}

/// The session of a console. It goes behind [`OauthHttpMiddleware`](crate::OauthHttpMiddleware).
pub struct SessionRouter;

impl SessionRouter {
    pub fn router() -> Router {
        Router::new().route(SessionRoutes::ME, get(Self::me))
    }

    async fn me(user: UserInfo) -> Json<MeDto> {
        Json(MeDto {
            user_id: user.id().to_string(),
            username: user.username().map(str::to_string),
            email: user.email().map(str::to_string),
            role: user.role().to_string(),
            root: user.is_root(),
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MeDto {
    user_id: String,
    username: Option<String>,
    email: Option<String>,
    role: String,
    /// Whether it is the root, who sees and acts on everything.
    root: bool,
}
