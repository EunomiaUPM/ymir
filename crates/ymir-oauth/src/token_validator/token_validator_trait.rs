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

use async_trait::async_trait;

use ymir_core::errors::Outcome;
use ymir_core::types::http::USER_TOKEN_HEADER;
use ymir_core::types::oauth::UserInfo;

/// Port each identity provider implements: who is behind a request's bearer token.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait OauthTokenValidatorTrait: Send + Sync + 'static {
    /// The user behind `token`, `None` when the request carries none; any failure is a 401.
    async fn validate_token<'a>(&self, token: Option<&'a str>) -> Outcome<UserInfo>;

    /// Header where the user's token comes (lowercase); the HTTP middleware reads it before
    /// `Authorization`.
    fn user_header(&self) -> &str {
        USER_TOKEN_HEADER
    }
}
