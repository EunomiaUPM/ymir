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

use chrono::{DateTime, Utc};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use ymir_core::types::access::{RolePath, Visibility};
use ymir_gnap::GrantStatus;
use ymir_gnap::grant_request::GrantKind;
use ymir_vc::types::VcTypeConfig;

/// A grant this participant received, as AS.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(DeriveEntityModel), sea_orm(table_name = "received_grants"))]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key))]
    pub id: String,
    pub role: RolePath,
    /// Who sees the grant beyond the roles that handle it.
    pub visibility: Visibility,
    pub participant_nick: String,
    /// Set when the grant is approved: the peer that got access.
    pub participant_id: Option<String>,
    pub kind: GrantKind,
    /// Set when the access token is issued, and on each rotation.
    pub final_token_hash: Option<String>,
    /// Set with `final_token_hash`.
    pub final_expires_at: Option<DateTime<Utc>>,
    /// Set when the access token is issued.
    pub managing_id: Option<String>,
    /// Set with `final_token_hash`.
    pub managing_token_hash: Option<String>,
    /// Set with `final_token_hash`.
    pub managing_expires_at: Option<DateTime<Utc>>,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub vc_type_config: Option<Vec<VcTypeConfig>>,
    pub status: GrantStatus,
    pub created_at: DateTime<Utc>,
    /// Set when the grant ends.
    pub ended_at: Option<DateTime<Utc>>,
}

/// The new access and managing tokens of a rotation, as stored.
#[derive(Clone, Debug)]
pub struct FinalRotation {
    pub final_token_hash: String,
    pub final_expires_at: DateTime<Utc>,
    pub managing_token_hash: String,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub id: String,
    pub role: RolePath,
    pub visibility: Visibility,
    pub participant_nick: String,
    pub vc_type_config: Option<Vec<VcTypeConfig>>,
    pub kind: GrantKind,
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        Self {
            id: plan.id,
            role: plan.role,
            visibility: plan.visibility,
            participant_nick: plan.participant_nick,
            participant_id: None,
            kind: plan.kind,
            final_token_hash: None,
            final_expires_at: None,
            managing_id: None,
            managing_token_hash: None,
            managing_expires_at: None,
            vc_type_config: plan.vc_type_config,
            status: GrantStatus::Pending,
            created_at: Utc::now(),
            ended_at: None,
        }
    }
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}

/// Filter over grants this connector received.
///
/// Visibility: grants assigned to the caller's role or to a role below it, any `Public` one, and
/// any that grants a registered dataset the caller sees.
#[derive(Debug, Clone)]
pub struct ListFilter {
    /// Caller's id and role.
    pub user_id: String,
    pub role: RolePath,
    pub kind: GrantKind,
    pub nick_contains: Option<String>,
    pub status: Option<GrantStatus>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
