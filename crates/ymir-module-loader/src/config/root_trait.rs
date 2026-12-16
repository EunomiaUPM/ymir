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


use ymir_oauth::config::OauthConfigTrait;
#[cfg(feature = "sea-orm")]
use ymir_data::config::DatabaseConfigTrait;

use super::ConnectionConfigTrait;

/// What [`RootContext::connect`](crate::RootContext::connect) reads from the agent's config:
/// connection and OAuth and, with `sea-orm`, the database. Every type with those has it.
#[cfg(feature = "sea-orm")]
pub trait RootConfigTrait: ConnectionConfigTrait + OauthConfigTrait + DatabaseConfigTrait {}

#[cfg(feature = "sea-orm")]
impl<T: ConnectionConfigTrait + OauthConfigTrait + DatabaseConfigTrait> RootConfigTrait for T {}

/// What [`RootContext::connect`](crate::RootContext::connect) reads from the agent's config:
/// connection and OAuth. Every type with those has it.
#[cfg(not(feature = "sea-orm"))]
pub trait RootConfigTrait: ConnectionConfigTrait + OauthConfigTrait {}

#[cfg(not(feature = "sea-orm"))]
impl<T: ConnectionConfigTrait + OauthConfigTrait> RootConfigTrait for T {}
