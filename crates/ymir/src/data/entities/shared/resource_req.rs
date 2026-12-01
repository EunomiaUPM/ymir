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

use crate::services::repo::postgres::IntoOverwriteActive;
use crate::types::gnap::grant_request::access::{AccessTokenFlag, ResourceAccess};
use crate::types::gnap::access_token::AccessToken;
use sea_orm::ActiveValue;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "resources_reqs")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: String, // REQUEST
    #[sea_orm(column_type = "JsonBinary")]
    pub access: Vec<ResourceAccess>, // REQUEST
    #[sea_orm(column_type = "JsonBinary")]
    pub granted: Option<Vec<ResourceAccess>>, // RESPONSE
    pub label: Option<String>, // REQUEST
    #[sea_orm(column_type = "JsonBinary")]
    pub flags: Option<Vec<AccessTokenFlag>>, // REQUEST
}

impl IntoOverwriteActive<ActiveModel> for Model {
    fn into_active(self) -> ActiveModel {
        ActiveModel {
            id: ActiveValue::Set(self.id),
            access: ActiveValue::Set(self.access),
            granted: ActiveValue::Set(self.granted),
            label: ActiveValue::Set(self.label),
            flags: ActiveValue::Set(self.flags),
        }
    }
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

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
