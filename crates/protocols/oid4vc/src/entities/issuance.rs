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

use crate::issuance::BuildCtx;
use chrono::{DateTime, Duration, Utc};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use ymir_core::types::access::RolePath;
use ymir_core::utils::create_opaque_token;
use ymir_vc::types::VcTypeConfig;

/// A credential this participant issues (OpenID4VCI, Pre-Authorized Code flow).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "sea-orm",
    derive(DeriveEntityModel),
    sea_orm(table_name = "issuances")
)]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub id: String,
    pub role: RolePath,
    pub subject_name: String,
    pub pre_auth_code: String,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub vc_type_config: Vec<VcTypeConfig>,
    pub token: String,
    /// Lifetime of `token`, in seconds.
    pub token_expiration: i64,
    /// Set when `token` is given for `pre_auth_code`, which is spent from then on.
    pub token_issued_at: Option<DateTime<Utc>>,
    pub aud: String,
    pub issuer_did: String,
    pub credential_id: String,
    /// Set when the credential is issued.
    pub credential: Option<String>,
    pub build_ctx: BuildCtx,
}

impl Model {
    /// Whether the lifetime of `token` is over at `now`; never, if nobody noted when it was given.
    pub fn token_expired(&self, now: DateTime<Utc>) -> bool {
        self.token_issued_at
            .is_some_and(|at| now >= at + Duration::seconds(self.token_expiration))
    }
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub role: RolePath,
    pub id: String,
    pub subject_name: String,
    pub vc_type_config: Vec<VcTypeConfig>,
    pub aud: String,
    pub issuer_did: String,
    pub build_ctx: BuildCtx,
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        Self {
            id: plan.id,
            role: plan.role,
            subject_name: plan.subject_name,
            pre_auth_code: create_opaque_token(),
            vc_type_config: plan.vc_type_config,
            token: create_opaque_token(),
            token_expiration: 600,
            token_issued_at: None,
            aud: plan.aud,
            issuer_did: plan.issuer_did,
            credential_id: format!("urn:uuid:{}", Uuid::new_v4()),
            credential: None,
            build_ctx: plan.build_ctx,
        }
    }
}

#[cfg(feature = "sea-orm")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "sea-orm")]
impl ActiveModelBehavior for ActiveModel {}
