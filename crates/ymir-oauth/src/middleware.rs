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

use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::http::{HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use ymir_core::errors::{AppResult, Errors, Outcome};

use crate::token_validator::OauthTokenValidatorTrait;

/// Authenticates the requests of a router: put [`run`](Self::run) as a route layer with the
/// validator as state; handlers take the caller as a `UserInfo` extractor.
pub struct OauthHttpMiddleware;

impl OauthHttpMiddleware {
    /// Reads the user's token (the validator's `user_header`, else the bearer of `Authorization`),
    /// asks the validator for the user and stores it in the request; any failure is a 401.
    pub async fn run(
        State(validator): State<Arc<dyn OauthTokenValidatorTrait>>,
        mut req: Request,
        next: Next,
    ) -> AppResult<Response> {
        let token = Self::token(&req, validator.user_header());
        let user = validator.validate_token(token.as_deref()).await?;
        req.extensions_mut().insert(user);
        let mut resp = next.run(req).await;
        Self::security_headers(&mut resp);
        Ok(resp)
    }

    /// The bearer of `Authorization`, trimmed; the scheme in any case (RFC 9110 §11.1).
    pub fn bearer(headers: &HeaderMap) -> Outcome<&str> {
        headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(bearer_of)
            .ok_or_else(|| Errors::unauthorized("missing or malformed Authorization header"))
    }

    fn token(req: &Request, user_header: &str) -> Option<String> {
        req.headers()
            .get(user_header)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| Self::bearer(req.headers()).ok())
            .map(str::to_string)
    }

    /// Until the boot sets them on every response.
    fn security_headers(resp: &mut Response) {
        let headers = resp.headers_mut();
        headers.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
        headers.insert("x-frame-options", HeaderValue::from_static("SAMEORIGIN"));
        headers.insert(
            "referrer-policy",
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        );
    }
}

/// The token of a `Bearer <token>` value: the scheme in any case, the token trimmed and not blank.
pub(crate) fn bearer_of(value: &str) -> Option<&str> {
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && !token.is_empty()).then_some(token)
}
