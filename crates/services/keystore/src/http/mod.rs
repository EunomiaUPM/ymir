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
//! The keystore API: parameters and secrets per user and of the system, and the routers the host
//! nests under it.

mod config_sections;
mod identity;
mod parameters;
mod routes;
mod secrets;

pub use config_sections::ConfigSectionsRouter;
pub use identity::IdentityRouter;
pub use parameters::ParameterRouter;
pub use routes::{IdentityRoutes, LiveRoutes, ParameterRoutes, SecretRoutes, SystemRoutes};
pub use secrets::SecretRouter;

/// Query string of a listing: a key prefix and, for the root, a user.
pub type PrefixQuery = QuerySpec<PrefixFilter>;

use std::sync::Arc;

use crate::services::parameters::ParameterStoreTrait;
use crate::services::secrets::SecretStoreTrait;
use axum::Router;
use axum::extract::Request;
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use ymir_core::errors::{AppResult, Errors};
use ymir_core::types::access::{RoleTrait, SYSTEM_USER_ID, UserInfo};
use ymir_data::query::QuerySpec;
use ymir_oauth::token_validator::OauthTokenValidatorTrait;

use crate::entities::PrefixFilter;

pub struct KeystoreRouter {
    parameters: Arc<dyn ParameterStoreTrait>,
    secrets: Arc<dyn SecretStoreTrait>,
    validator: Arc<dyn OauthTokenValidatorTrait>,
    extra: Vec<(String, Router)>,
    per_user: bool,
}

impl KeystoreRouter {
    pub fn new(
        parameters: Arc<dyn ParameterStoreTrait>,
        secrets: Arc<dyn SecretStoreTrait>,
        validator: Arc<dyn OauthTokenValidatorTrait>,
    ) -> Self {
        Self {
            parameters,
            secrets,
            validator,
            extra: Vec::new(),
            per_user: true,
        }
    }

    /// Only the system scope: for agents without users of their own (heimdall).
    pub fn system_only(mut self) -> Self {
        self.per_user = false;
        self
    }

    /// Hosts another router under `prefix`, behind the same OAuth guard.
    pub fn nest(mut self, prefix: impl Into<String>, router: Router) -> Self {
        self.extra.push((prefix.into(), router));
        self
    }

    pub fn router(self) -> Router {
        let parameters_router = ParameterRouter::new(self.parameters).router();
        let secrets_router = SecretRouter::new(self.secrets).router();

        let system = Router::new()
            .nest(ParameterRoutes::PREFIX, parameters_router.clone())
            .nest(SecretRoutes::PREFIX, secrets_router.clone())
            .route_layer(from_fn(as_system));
        let per_user = if self.per_user {
            Router::new()
                .nest(ParameterRoutes::PREFIX, parameters_router)
                .nest(SecretRoutes::PREFIX, secrets_router)
                .route_layer(from_fn(not_system))
        } else {
            Router::new()
        };

        let mut router = per_user.nest(SystemRoutes::PREFIX, system);
        for (prefix, extra) in self.extra {
            router = router.nest(&prefix, extra);
        }
        router.route_layer(axum::middleware::from_fn_with_state(
            self.validator,
            ymir_oauth::OauthHttpMiddleware::run,
        ))
    }
}

fn caller(req: &Request) -> AppResult<UserInfo> {
    req.extensions()
        .get::<UserInfo>()
        .cloned()
        .ok_or_else(|| Errors::unauthorized("authentication required: missing user"))
}

/// System scope: only the root, acting as the `system` owner (the agent's own entries).
async fn as_system(mut req: Request, next: Next) -> AppResult<Response> {
    caller(&req)?.require_root()?;
    req.extensions_mut()
        .insert(ymir_oauth::acting_as(SYSTEM_USER_ID));
    Ok(next.run(req).await)
}

/// Per-user scope: the `system` owner only as the root (the dev static user is `system` and root).
async fn not_system(req: Request, next: Next) -> AppResult<Response> {
    let user = caller(&req)?;
    if user.id() == SYSTEM_USER_ID && !user.is_root() {
        return Err(Errors::forbidden(
            "the system entries are under /system and require root",
        ));
    }
    Ok(next.run(req).await)
}
