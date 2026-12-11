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
use ymir_core::types::access::{RolePath, UserInfo, UserTrait, Visibility};
use ymir_gnap::GrantStatus;
use ymir_gnap::grant_request::GrantKind;
use ymir_vc::types::VcTypeConfig;

use crate::entities::shared::participant_relation::ANONYMOUS_USER_ID;

/// A grant this participant asked a peer for, as client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(DeriveEntityModel), sea_orm(table_name = "sent_grants"))]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key))]
    pub id: String,
    pub role: RolePath,
    pub user_id: String,
    /// Login name of `user_id` when the grant was requested, to show who asked for it.
    pub username: Option<String>,
    /// The peer asked.
    pub participant_id: String,
    pub participant_nick: String,
    /// Visibility the peer's relation gets once the grant completes.
    pub visibility: Visibility,
    pub grant_endpoint: String,
    pub kind: GrantKind,
    pub status: GrantStatus,
    /// Set when the peer issues the access token, and on each rotation.
    pub final_token: Option<String>,
    /// Set with `final_token`.
    pub final_expires_at: Option<DateTime<Utc>>,
    /// Set with `final_token`.
    pub managing_uri: Option<String>,
    /// Set with `final_token`.
    pub managing_token: Option<String>,
    /// Set with `final_token`.
    pub managing_expires_at: Option<DateTime<Utc>>,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub vc_type_config: Option<Vec<VcTypeConfig>>,
    /// Set when the peer offers the credential.
    pub vc_uri: Option<String>,
    /// Set when the peer answers: the id it gave the grant.
    pub as_assigned_id: Option<String>,
    /// Whether credentials are redeemed or presented without asking.
    pub auto: bool,
    pub requested: bool,
    pub created_at: DateTime<Utc>,
    /// Set when the grant ends.
    pub ended_at: Option<DateTime<Utc>>,
}

impl Model {
    /// The grant as `user` may get it: whole if it reaches it (author, a role above, root); else
    /// without its tokens, managing URI and offer URI, and without its author if `Anonymous`.
    pub fn seen_by(mut self, user: &UserInfo) -> Self {
        if user.reaches(&self.user_id, &self.role) {
            return self;
        }
        self.final_token = None;
        self.managing_uri = None;
        self.managing_token = None;
        self.vc_uri = None;
        if self.visibility == Visibility::Anonymous {
            self.user_id = ANONYMOUS_USER_ID.to_string();
            self.username = None;
        }
        self
    }
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub id: String,
    pub role: RolePath,
    pub user_id: String,
    pub username: Option<String>,
    pub participant_id: String,
    pub participant_nick: String,
    pub visibility: Visibility,
    pub vc_type_config: Option<Vec<VcTypeConfig>>,
    pub grant_endpoint: String,
    pub kind: GrantKind,
    pub auto: Option<bool>,
    pub requested: bool,
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        Self {
            id: plan.id,
            role: plan.role,
            user_id: plan.user_id,
            username: plan.username,
            participant_id: plan.participant_id,
            participant_nick: plan.participant_nick,
            visibility: plan.visibility,
            grant_endpoint: plan.grant_endpoint,
            kind: plan.kind,
            status: GrantStatus::Processing,
            final_token: None,
            final_expires_at: None,
            managing_uri: None,
            managing_token: None,
            managing_expires_at: None,
            vc_type_config: plan.vc_type_config,
            vc_uri: None,
            as_assigned_id: None,
            auto: plan.auto.unwrap_or(false),
            requested: plan.requested,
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

/// Filter over the grants of one `kind` this connector sent.
///
/// Visibility: the caller's own grants, those requested under a role strictly below the
/// caller's, and those of anyone that are not `Private`. Users sharing the caller's exact role do
/// not see each other's private grants; the root sees them all. VC requests are created
/// `Public`, since credentials belong to the whole connector.
#[derive(Debug, Clone)]
pub struct ListFilter {
    /// Caller and the role it acts under; its own grants are always listed.
    pub tenant: UserInfo,
    /// Access-token grants or VC requests; a listing never mixes them.
    pub kind: GrantKind,
    pub participant_id_contains: Option<String>,
    pub nick_contains: Option<String>,
    pub status: Option<GrantStatus>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
