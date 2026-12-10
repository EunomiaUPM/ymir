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

use crate::entities::wallet::vc;
use ymir_core::errors::{Errors, Outcome};
use crate::repo::postgres::BasicPostgresRepo;
use crate::repo::traits::wallet::VcRepoTrait;
use ymir_vc::types::VcType;
use async_trait::async_trait;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

pub struct VcPostgresRepo {
    db: DatabaseConnection,
}

impl VcPostgresRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl BasicPostgresRepo for VcPostgresRepo {
    type Entity = vc::Entity;
    type Plan = vc::Model;

    fn db(&self) -> &DatabaseConnection {
        &self.db
    }
}

#[async_trait]
impl VcRepoTrait for VcPostgresRepo {
    async fn filter_by_type(&self, r#type: VcType) -> Outcome<Vec<vc::Model>> {
        vc::Entity::find()
            .filter(vc::Column::VcType.eq(r#type))
            .all(self.db())
            .await
            .map_err(|e| Errors::db("Unable to get participant by type").with_source(e))
    }
}
