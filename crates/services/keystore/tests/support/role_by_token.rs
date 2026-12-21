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

//! A token validator for router tests: `root-tok` is the root, `user-tok` a tenant user.

use async_trait::async_trait;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::access::UserInfo;
use ymir_oauth::token_validator::OauthTokenValidatorTrait;

use super::scopes::TestUsers;

/// Root for `root-tok`, `ana` under `/admin/upm` for `user-tok`; anything else is a 401.
pub struct RoleByToken;

#[async_trait]
impl OauthTokenValidatorTrait for RoleByToken {
    async fn validate_token<'a>(&self, token: Option<&'a str>) -> Outcome<UserInfo> {
        match token {
            Some("root-tok") => Ok(TestUsers::root()),
            Some("user-tok") => Ok(TestUsers::user("ana", "/admin/upm")),
            _ => Err(Errors::unauthorized("bad token")),
        }
    }
}
