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

use crate::dids::{Did, DidBuilder, DidDocument, DidService, DidType, Identity};
use crate::keys::KeyRef;
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use ymir_core::errors::Outcome;

/// A DID of the wallet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "sea-orm",
    derive(DeriveEntityModel),
    sea_orm(table_name = "dids")
)]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub id: String,
    pub did: String,
    pub alias: String,
    pub r#default: bool,
    pub r#type: DidType,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub keys: Vec<KeyRef>,
    pub default_key: KeyRef,
    pub did_document: DidDocument,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub service: Option<Vec<DidService>>,
}

impl Model {
    /// The identity this DID gives: the DID, its document and its default key.
    pub fn identity(&self) -> Outcome<Identity> {
        Ok(Identity::new(
            Did::parse(&self.did)?,
            self.did_document.clone(),
            self.default_key.clone(),
        ))
    }
}

/// What a client sends to create a DID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub alias: String,
    pub builder: DidBuilder,
    pub keys: Vec<String>,
    pub service: Option<Vec<DidService>>,
    /// PEM certificate of the first key, published as its `x5c`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cert: Option<String>,
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}
