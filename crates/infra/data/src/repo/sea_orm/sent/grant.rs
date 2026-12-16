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
use chrono::{DateTime, Utc};
use sea_orm::sea_query::{Condition, Expr, Func};
use sea_orm::{ActiveValue, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder};

use crate::repo::sea_orm::SeaOrmRepo;
use crate::repo::sea_orm::{KeysetPager, Like};
use crate::repo::traits::PagedRepoTrait;
use crate::repo::traits::sent::SentGrantListFilter;
use crate::repo::traits::sent::SentGrantRepoTrait;
use crate::{ListPage, ListSort, Listed};
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::access::{RoleTrait, UserInfo, Visibility};
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::sent_grant as grant;
use ymir_gnap::entities::sent_grant::Model;
use ymir_gnap::grant_request::GrantKind;

impl SeaOrmRepo<grant::Entity> {
    /// Grants `user` sees: its own, those requested under a role below its own, and any not
    /// `Private`; every grant for the root.
    fn visible_to(user: &UserInfo) -> Condition {
        if user.is_root() {
            return Condition::all();
        }
        Condition::any()
            .add(grant::Column::UserId.eq(user.id()))
            .add(grant::Column::Role.like(Like::below(user.role())))
            .add(grant::Column::Visibility.ne(Visibility::Private))
    }
}

#[async_trait]
impl PagedRepoTrait for SeaOrmRepo<grant::Entity> {
    type Filter = SentGrantListFilter;
    type Item = Model;

    async fn find_page(
        &self,
        filter: &SentGrantListFilter,
        page: &ListPage,
    ) -> Outcome<Listed<Model>> {
        let mut select = grant::Entity::find()
            .filter(grant::Column::Kind.eq(filter.kind.clone()))
            .filter(Self::visible_to(&filter.tenant));
        if let Some(id) = &filter.participant_id_contains {
            select = select.filter(grant::Column::ParticipantId.like(Like::contains(id)));
        }
        if let Some(nick) = &filter.nick_contains {
            select = select.filter(
                Expr::expr(Func::lower(Expr::col(grant::Column::ParticipantNick)))
                    .like(Like::contains(&nick.to_lowercase())),
            );
        }
        if let Some(status) = &filter.status {
            select = select.filter(grant::Column::Status.eq(status.clone()));
        }
        if let Some(after) = filter.created_after {
            select = select.filter(grant::Column::CreatedAt.gte(after));
        }
        if let Some(before) = filter.created_before {
            select = select.filter(grant::Column::CreatedAt.lte(before));
        }
        let timestamp = match page.sort {
            ListSort::Created => Expr::col(grant::Column::CreatedAt).into(),
            // Open grants have no end yet; they sort by creation.
            ListSort::Updated => Func::coalesce([
                Expr::col(grant::Column::EndedAt).into(),
                Expr::col(grant::Column::CreatedAt).into(),
            ])
            .into(),
        };
        KeysetPager::fetch(self.db(), select, timestamp, grant::Column::Id, page).await
    }
}

#[async_trait]
impl SentGrantRepoTrait for SeaOrmRepo<grant::Entity> {
    async fn get_active_access(
        &self,
        user_id: &str,
        participant_id: &str,
    ) -> Outcome<Option<Model>> {
        grant::Entity::find()
            .filter(grant::Column::UserId.eq(user_id))
            .filter(grant::Column::ParticipantId.eq(participant_id))
            .filter(grant::Column::Kind.eq(GrantKind::AccessToken))
            .filter(grant::Column::Status.eq(GrantStatus::Approved))
            .filter(grant::Column::FinalToken.is_not_null())
            .order_by_desc(grant::Column::CreatedAt)
            .one(self.db())
            .await
            .map_err(|e| Errors::db("Unable to get active access grant").with_source(e))
    }

    async fn has_open_access(
        &self,
        user_id: &str,
        participant_id: &str,
        processing_since: DateTime<Utc>,
    ) -> Outcome<bool> {
        let open = grant::Entity::find()
            .filter(grant::Column::UserId.eq(user_id))
            .filter(grant::Column::ParticipantId.eq(participant_id))
            .filter(grant::Column::Kind.eq(GrantKind::AccessToken))
            .filter(
                Condition::any()
                    .add(grant::Column::Status.eq(GrantStatus::Pending))
                    .add(
                        Condition::all()
                            .add(grant::Column::Status.eq(GrantStatus::Processing))
                            .add(grant::Column::CreatedAt.gt(processing_since)),
                    ),
            )
            .count(self.db())
            .await
            .map_err(|e| Errors::db("Unable to count open access grants").with_source(e))?;
        Ok(open > 0)
    }

    async fn finalize_expired(&self, now: DateTime<Utc>) -> Outcome<u64> {
        let changes = grant::ActiveModel {
            status: ActiveValue::Set(GrantStatus::Finalized),
            ended_at: ActiveValue::Set(Some(now)),
            ..Default::default()
        };
        let result = grant::Entity::update_many()
            .set(changes)
            .filter(grant::Column::Kind.eq(GrantKind::AccessToken))
            .filter(grant::Column::Status.eq(GrantStatus::Approved))
            .filter(
                Condition::any()
                    .add(grant::Column::ManagingExpiresAt.lt(now))
                    .add(
                        Condition::all()
                            .add(grant::Column::ManagingUri.is_null())
                            .add(grant::Column::FinalExpiresAt.lt(now)),
                    ),
            )
            .exec(self.db())
            .await
            .map_err(|e| Errors::db("Unable to finalize expired grants").with_source(e))?;
        Ok(result.rows_affected)
    }
    async fn finalize_stale_pending(
        &self,
        created_before: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Outcome<u64> {
        let changes = grant::ActiveModel {
            status: ActiveValue::Set(GrantStatus::Finalized),
            ended_at: ActiveValue::Set(Some(now)),
            ..Default::default()
        };
        let result = grant::Entity::update_many()
            .set(changes)
            .filter(grant::Column::Status.is_in([GrantStatus::Processing, GrantStatus::Pending]))
            .filter(grant::Column::CreatedAt.lt(created_before))
            .exec(self.db())
            .await
            .map_err(|e| Errors::db("Unable to finalize stale grants").with_source(e))?;
        Ok(result.rows_affected)
    }
}
