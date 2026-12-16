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

use async_trait::async_trait;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

use crate::repo::sea_orm::SeaOrmRepo;
use crate::repo::traits::received::RecvInteractionRepoTrait;
use ymir_core::errors::Outcome;
use ymir_gnap::entities::received_interaction as interaction;
use ymir_gnap::entities::received_interaction::Model;

#[async_trait]
impl RecvInteractionRepoTrait for SeaOrmRepo<interaction::Entity> {
    async fn get_by_continuation_id(&self, continuation_id: &str) -> Outcome<Model> {
        let query = interaction::Entity::find()
            .filter(interaction::Column::ContinuationId.eq(continuation_id))
            .order_by_desc(interaction::Column::CreatedAt);
        self.find_one(query, "continuation_id", continuation_id)
            .await
    }

    async fn get_latest_by_grant(&self, grant_id: &str) -> Outcome<interaction::Model> {
        let query = interaction::Entity::find()
            .filter(interaction::Column::GrantId.eq(grant_id))
            .order_by_desc(interaction::Column::CreatedAt);
        self.find_one(query, "grant_id", grant_id).await
    }
}
