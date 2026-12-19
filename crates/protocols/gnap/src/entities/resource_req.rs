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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use crate::access_token::AccessToken;
use crate::grant_request::access::{AccessTokenFlag, ResourceAccess};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// What a received grant asks for, and what it got.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "sea-orm",
    derive(DeriveEntityModel),
    sea_orm(table_name = "resource_requests")
)]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub id: String,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub access: Vec<ResourceAccess>,
    /// Set when the grant is approved: what was granted.
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub granted: Option<Vec<ResourceAccess>>,
    pub label: Option<String>,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub flags: Option<Vec<AccessTokenFlag>>,
}

impl Model {
    /// The access token `token` for this request: what was granted, else what was asked.
    pub fn access_token(&self, token: impl Into<String>) -> AccessToken {
        AccessToken {
            value: token.into(),
            label: self.label.clone(),
            manage: None,
            access: self.granted.clone().unwrap_or_else(|| self.access.clone()),
            expires_in: None,
            key: None,
            flags: self.flags.clone(),
        }
    }
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}
