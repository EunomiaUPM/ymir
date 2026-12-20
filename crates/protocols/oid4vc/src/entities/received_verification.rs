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

use crate::verification::{PresentedVcs, VerificationStatus};
use chrono::{DateTime, Utc};
#[cfg(feature = "sea-orm")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use ymir_core::utils::create_opaque_token;
use ymir_vc::types::VcRequirement;

/// A presentation this participant asked for, as verifier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "sea-orm",
    derive(DeriveEntityModel),
    sea_orm(table_name = "received_verifications")
)]
pub struct Model {
    #[cfg_attr(feature = "sea-orm", sea_orm(primary_key, auto_increment = false))]
    pub id: String,
    pub grant_id: String,
    pub state: String,
    pub nonce: String,
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub vc_type: Vec<VcRequirement>,
    /// The response URI, ending in `state`.
    pub audience: String,
    /// Set when the wallet presents.
    pub holder: Option<String>,
    /// Set when the wallet presents.
    pub vpt: Option<String>,
    /// Set when the wallet presents.
    #[cfg_attr(feature = "sea-orm", sea_orm(column_type = "JsonBinary"))]
    pub vcs: PresentedVcs,
    pub status: VerificationStatus,
    pub created_at: DateTime<Utc>,
    /// Set when the wallet answers.
    pub ended_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub grant_id: String,
    /// The response URI without `state`.
    pub audience: String,
    pub vc_type: Vec<VcRequirement>,
}

impl From<Plan> for Model {
    fn from(plan: Plan) -> Self {
        let state = create_opaque_token();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            grant_id: plan.grant_id,
            audience: format!("{}/{state}", plan.audience),
            state,
            nonce: create_opaque_token(),
            vc_type: plan.vc_type,
            holder: None,
            vpt: None,
            vcs: PresentedVcs::default(),
            status: VerificationStatus::Pending,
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
