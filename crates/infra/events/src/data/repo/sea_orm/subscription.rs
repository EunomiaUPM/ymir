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

//! Subscription repository.

use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter,
    QueryTrait,
};
use uuid::Uuid;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::Secret;
use ymir_data::paginated_spec::{Page, Sort};
use ymir_data::repo::sea_orm::{Executor, OwnerScopeExt};
use ymir_oauth::{Owner, OwnerScope};

use crate::data::repo::sea_orm::listing::NaiveKeyset;
use crate::data::repo::sea_orm::orm::subscription;
use crate::data::repo::traits::EventSubscriptionRepoTrait;
use crate::entities::SubscriptionFilter;
use crate::entities::SubscriptionRecord;
use crate::entities::Topic;
use crate::entities::TopicPattern;
use crate::entities::{CreateSubscriptionDto, UpdateSubscriptionDto};

/// Active subscriptions and when they were read, shared by the repositories of one factory.
pub(crate) type ActiveSubscriptionsCache = Arc<RwLock<Option<(Instant, Vec<SubscriptionRecord>)>>>;

#[derive(Clone)]
pub struct SeaOrmSubscriptionRepo {
    db: Executor,
    // Short-lived cache avoids polling active subscriptions on every emitted event.
    active_cache: ActiveSubscriptionsCache,
}

impl SeaOrmSubscriptionRepo {
    const CACHE_TTL: Duration = Duration::from_secs(2);

    pub fn new(db: impl Into<Executor>) -> Self {
        Self::with_cache(db, ActiveSubscriptionsCache::default())
    }

    /// The repository on `db` sharing `active_cache` with others (a transaction and the pool).
    pub(crate) fn with_cache(
        db: impl Into<Executor>,
        active_cache: ActiveSubscriptionsCache,
    ) -> Self {
        Self {
            db: db.into(),
            active_cache,
        }
    }

    fn invalidate_cache(&self) {
        if let Ok(mut guard) = self.active_cache.write() {
            *guard = None;
        }
    }

    async fn load_active(&self) -> Outcome<Vec<SubscriptionRecord>> {
        if let Ok(guard) = self.active_cache.read()
            && let Some((cached_at, records)) = &*guard
            && cached_at.elapsed() < Self::CACHE_TTL
        {
            return Ok(records.clone());
        }
        let models = subscription::Entity::find()
            .filter(subscription::Column::Active.eq(true))
            .all(&self.db)
            .await
            .map_err(|e| Errors::db("failed to list subscriptions").with_source(e))?;
        let mut records = Vec::with_capacity(models.len());
        for model in models {
            records.push(model.into_domain()?);
        }
        if let Ok(mut guard) = self.active_cache.write() {
            *guard = Some((Instant::now(), records.clone()));
        }
        Ok(records)
    }
}

#[async_trait]
impl EventSubscriptionRepoTrait for SeaOrmSubscriptionRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_subscription(
        &self,
        owner: Owner,
        dto: CreateSubscriptionDto,
    ) -> Outcome<SubscriptionRecord> {
        let id = format!("urn:uuid:{}", Uuid::new_v4());
        let pattern = TopicPattern::new(&dto.topic_pattern)
            .map_err(|e| Errors::format(BadFormat::Received, e))?;

        let headers_val = dto
            .headers
            .as_ref()
            .map(|h| serde_json::to_value(h).unwrap_or_default());

        let delivery_format = dto.delivery_format.unwrap_or_default();

        let active = subscription::ActiveModel {
            id: ActiveValue::Set(id.clone()),
            user_id: ActiveValue::Set(owner.user_id.clone()),
            user_role: ActiveValue::Set(owner.role.clone()),
            visibility: ActiveValue::Set(owner.visibility.clone()),
            callback_address: ActiveValue::Set(dto.callback_address.clone()),
            topic_pattern: ActiveValue::Set(dto.topic_pattern),
            secret: ActiveValue::Set(dto.secret.clone().map(Secret::into_exposed)),
            headers: ActiveValue::Set(headers_val),
            retry_limit: ActiveValue::Set(dto.retry_limit.map(|r| r as i32)),
            delivery_format: ActiveValue::Set(delivery_format.as_str().to_string()),
            active: ActiveValue::Set(true),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(None),
            expiration_time: ActiveValue::Set(dto.expiration_time.map(|e| e.naive_utc())),
        };

        subscription::Entity::insert(active)
            .exec_without_returning(&self.db)
            .await
            .map_err(|e| Errors::db("failed to create subscription").with_source(e))?;
        self.invalidate_cache();

        Ok(SubscriptionRecord {
            id,
            owner,
            callback_address: dto.callback_address,
            topic_pattern: pattern,
            secret: dto.secret,
            headers: dto.headers,
            retry_limit: dto.retry_limit,
            delivery_format,
            active: true,
            created_at: Utc::now(),
            updated_at: None,
            expiration_time: dto.expiration_time,
        })
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_subscription(
        &self,
        scope: &OwnerScope,
        id: &str,
    ) -> Outcome<Option<SubscriptionRecord>> {
        let model = subscription::Entity::find()
            .filter(subscription::Column::Id.eq(id))
            .filter(scope.condition(
                subscription::Column::UserId,
                subscription::Column::UserRole,
                subscription::Column::Visibility,
            ))
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to query subscription").with_source(e))?;

        match model {
            Some(m) => Ok(Some(m.into_domain()?)),
            None => Ok(None),
        }
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn list_subscriptions(
        &self,
        scope: &OwnerScope,
        filter: &SubscriptionFilter,
        page: &Page,
        sort: &Sort,
    ) -> Outcome<(Vec<SubscriptionRecord>, u64)> {
        let query = subscription::Entity::find()
            .filter(scope.condition(
                subscription::Column::UserId,
                subscription::Column::UserRole,
                subscription::Column::Visibility,
            ))
            .apply_if(filter.active, |q, a| {
                q.filter(subscription::Column::Active.eq(a))
            });

        let total = query
            .clone()
            .count(&self.db)
            .await
            .map_err(|e| Errors::db("failed to count subscriptions").with_source(e))?;
        let models = NaiveKeyset::apply(
            query,
            page,
            sort,
            subscription::Column::CreatedAt,
            subscription::Column::Id,
        )
        .all(&self.db)
        .await
        .map_err(|e| Errors::db("failed to list subscriptions").with_source(e))?;

        let results = models
            .into_iter()
            .map(subscription::Model::into_domain)
            .collect::<Outcome<Vec<_>>>()?;
        Ok((results, total))
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn update_subscription(
        &self,
        scope: &OwnerScope,
        id: &str,
        mut dto: UpdateSubscriptionDto,
    ) -> Outcome<SubscriptionRecord> {
        let model = subscription::Entity::find()
            .filter(subscription::Column::Id.eq(id))
            .filter(scope.condition(
                subscription::Column::UserId,
                subscription::Column::UserRole,
                subscription::Column::Visibility,
            ))
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to find subscription").with_source(e))?
            .ok_or_else(|| Errors::missing_resource(id, "subscription not found"))?;

        let new_secret = dto.take_new_secret();
        let mut active: subscription::ActiveModel = model.into();
        if let Some(addr) = dto.callback_address {
            active.callback_address = ActiveValue::Set(addr);
        }
        if let Some(pat) = dto.topic_pattern {
            TopicPattern::new(&pat).map_err(|e| Errors::format(BadFormat::Received, e))?;
            active.topic_pattern = ActiveValue::Set(pat);
        }
        if let Some(secret) = new_secret {
            active.secret = ActiveValue::Set(Some(secret.into_exposed()));
        }
        if let Some(headers) = dto.headers {
            active.headers =
                ActiveValue::Set(Some(serde_json::to_value(headers).unwrap_or_default()));
        }
        if dto.retry_limit.is_some() {
            active.retry_limit = ActiveValue::Set(dto.retry_limit.map(|r| r as i32));
        }
        if let Some(format) = dto.delivery_format {
            active.delivery_format = ActiveValue::Set(format.as_str().to_string());
        }
        if let Some(act) = dto.active {
            active.active = ActiveValue::Set(act);
        }
        if dto.expiration_time.is_some() {
            active.expiration_time = ActiveValue::Set(dto.expiration_time.map(|e| e.naive_utc()));
        }
        active.updated_at = ActiveValue::Set(Some(Utc::now().naive_utc()));

        let updated = active
            .update(&self.db)
            .await
            .map_err(|e| Errors::db("failed to update subscription").with_source(e))?;
        self.invalidate_cache();

        updated.into_domain()
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn delete_subscription(&self, scope: &OwnerScope, id: &str) -> Outcome<()> {
        subscription::Entity::delete_many()
            .filter(subscription::Column::Id.eq(id))
            .filter(scope.condition(
                subscription::Column::UserId,
                subscription::Column::UserRole,
                subscription::Column::Visibility,
            ))
            .exec(&self.db)
            .await
            .map_err(|e| Errors::db("failed to delete subscription").with_source(e))?;
        self.invalidate_cache();
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_matching_subscriptions(
        &self,
        owner: &Owner,
        topic: &Topic,
    ) -> Outcome<Vec<SubscriptionRecord>> {
        let records = self.load_active().await?;
        let matching = records
            .into_iter()
            .filter(|record| {
                record.matches(topic) && OwnerScope::seeing(&record.owner).admits_owner(owner)
            })
            .collect();
        Ok(matching)
    }
}
