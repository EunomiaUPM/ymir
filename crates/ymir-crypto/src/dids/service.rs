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

use ymir_core::impl_str_enum;
#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
pub struct DidService {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<DidServiceType>,
    r#type: String,
    #[serde(rename = "serviceEndpoint")]
    service_endpoint: String,
}

impl DidService {
    pub fn basic(r#type: DidServiceType, service_endpoint: String) -> Self {
        Self {
            id: None,
            r#type: r#type.to_string(),
            service_endpoint,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DidServiceType {
    AuthorizationServer,
    CredentialIssuer,
    FederatedCatalog,
    BitstringStatusList,
    Other(String),
}

impl_str_enum!(DidServiceType {
    AuthorizationServer => "AuthorizationServer",
    CredentialIssuer => "CredentialIssuer",
    FederatedCatalog => "FederatedCatalog",
    BitstringStatusList => "BitstringStatusList",
});

