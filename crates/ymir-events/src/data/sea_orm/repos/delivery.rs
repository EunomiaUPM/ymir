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

//! Delivery repository.

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, Condition, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use ymir_core::errors::{Errors, Outcome};
use ymir_data::db::Executor;
use ymir_oauth::OwnerScope;

use crate::data::repo::EventDeliveryRepo;
use crate::data::sea_orm::orm::delivery;
use crate::entities::delivery::DeliveryStatus;
use crate::entities::delivery::EventDeliveryRecord;

#[derive(Clone)]
pub struct SeaOrmDeliveryRepo {
    db: Executor,
}

impl SeaOrmDeliveryRepo {
    const STALE_PENDING_SECS: i64 = 30;

    pub fn new(db: impl Into<Executor>) -> Self {
        Self { db: db.into() }
    }
}

#[async_trait]
impl EventDeliveryRepo for SeaOrmDeliveryRepo {
    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_delivery(&self, d: &EventDeliveryRecord) -> Outcome<EventDeliveryRecord> {
        let active = delivery::ActiveModel::from_domain(d);
        delivery::Entity::insert(active)
            .exec_without_returning(&self.db)
            .await
            .map_err(|e| Errors::db("failed to create delivery record", Some(Box::new(e))))?;
        Ok(d.clone())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn create_deliveries_batch(&self, deliveries: &[EventDeliveryRecord]) -> Outcome<()> {
        if deliveries.is_empty() {
            return Ok(());
        }
        for chunk in deliveries.chunks(500) {
            let models: Vec<delivery::ActiveModel> = chunk
                .iter()
                .map(delivery::ActiveModel::from_domain)
                .collect();
            delivery::Entity::insert_many(models)
                .exec_without_returning(&self.db)
                .await
                .map_err(|e| {
                    Errors::db("failed to batch create delivery records", Some(Box::new(e)))
                })?;
        }
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_delivery(
        &self,
        scope: &OwnerScope,
        id: &str,
    ) -> Outcome<Option<EventDeliveryRecord>> {
        let model = delivery::Entity::find()
            .filter(delivery::Column::Id.eq(id))
            .filter(scope.condition(
                delivery::Column::UserId,
                delivery::Column::UserRole,
                delivery::Column::Visibility,
            ))
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to query delivery record", Some(Box::new(e))))?;

        match model {
            Some(m) => Ok(Some(m.into_domain()?)),
            None => Ok(None),
        }
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn get_due_retries(
        &self,
        now: DateTime<Utc>,
        limit: u64,
    ) -> Outcome<Vec<EventDeliveryRecord>> {
        let now_naive = now.naive_utc();
        let stale_cutoff = (now - Duration::seconds(Self::STALE_PENDING_SECS)).naive_utc();
        let due_condition = Condition::any()
            .add(
                Condition::all()
                    .add(delivery::Column::Status.eq(DeliveryStatus::Failed.as_str()))
                    .add(delivery::Column::NextRetryAt.lte(now_naive)),
            )
            .add(
                Condition::all()
                    .add(delivery::Column::Status.eq(DeliveryStatus::Pending.as_str()))
                    .add(delivery::Column::NextRetryAt.is_not_null())
                    .add(delivery::Column::NextRetryAt.lte(now_naive)),
            )
            .add(
                Condition::all()
                    .add(delivery::Column::Status.eq(DeliveryStatus::Pending.as_str()))
                    .add(delivery::Column::NextRetryAt.is_null())
                    .add(delivery::Column::CreatedAt.lte(stale_cutoff)),
            );

        let models = delivery::Entity::find()
            .filter(due_condition)
            .order_by_asc(delivery::Column::CreatedAt)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(|e| Errors::db("failed to query due retries", Some(Box::new(e))))?;

        let mut list = Vec::with_capacity(models.len());
        for m in models {
            list.push(m.into_domain()?);
        }
        Ok(list)
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn mark_delivered(&self, id: &str, attempts: u32, status_code: u16) -> Outcome<()> {
        if let Some(model) = delivery::Entity::find_by_id(id.to_string())
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to find delivery", Some(Box::new(e))))?
        {
            let mut active: delivery::ActiveModel = model.into();
            active.status = ActiveValue::Set(DeliveryStatus::Delivered.as_str().to_string());
            active.attempts = ActiveValue::Set(attempts as i32);
            active.last_attempt_at = ActiveValue::Set(Some(Utc::now().naive_utc()));
            active.delivered_at = ActiveValue::Set(Some(Utc::now().naive_utc()));
            active.response_status_code = ActiveValue::Set(Some(status_code as i32));
            active.error_message = ActiveValue::Set(None);
            active.next_retry_at = ActiveValue::Set(None);
            active
                .update(&self.db)
                .await
                .map_err(|e| Errors::db("failed to update delivery", Some(Box::new(e))))?;
        }
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn record_failed_attempt(
        &self,
        id: &str,
        attempts: u32,
        next_retry_at: Option<DateTime<Utc>>,
        error: &str,
        status_code: Option<u16>,
    ) -> Outcome<()> {
        if let Some(model) = delivery::Entity::find_by_id(id.to_string())
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to find delivery", Some(Box::new(e))))?
        {
            let mut active: delivery::ActiveModel = model.into();
            active.status = ActiveValue::Set(DeliveryStatus::Failed.as_str().to_string());
            active.attempts = ActiveValue::Set(attempts as i32);
            active.last_attempt_at = ActiveValue::Set(Some(Utc::now().naive_utc()));
            active.next_retry_at = ActiveValue::Set(next_retry_at.map(|t| t.naive_utc()));
            active.error_message = ActiveValue::Set(Some(error.to_string()));
            active.response_status_code = ActiveValue::Set(status_code.map(|s| s as i32));
            active
                .update(&self.db)
                .await
                .map_err(|e| Errors::db("failed to update delivery", Some(Box::new(e))))?;
        }
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn mark_dead_letter(&self, id: &str) -> Outcome<()> {
        if let Some(model) = delivery::Entity::find_by_id(id.to_string())
            .one(&self.db)
            .await
            .map_err(|e| Errors::db("failed to find delivery", Some(Box::new(e))))?
        {
            let mut active: delivery::ActiveModel = model.into();
            active.status = ActiveValue::Set(DeliveryStatus::DeadLetter.as_str().to_string());
            active.next_retry_at = ActiveValue::Set(None);
            active
                .update(&self.db)
                .await
                .map_err(|e| Errors::db("failed to update delivery", Some(Box::new(e))))?;
        }
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, err)]
    async fn list_by_event(
        &self,
        scope: &OwnerScope,
        event_id: &str,
    ) -> Outcome<Vec<EventDeliveryRecord>> {
        let models = delivery::Entity::find()
            .filter(delivery::Column::EventId.eq(event_id))
            .filter(scope.condition(
                delivery::Column::UserId,
                delivery::Column::UserRole,
                delivery::Column::Visibility,
            ))
            .all(&self.db)
            .await
            .map_err(|e| Errors::db("failed to list deliveries", Some(Box::new(e))))?;

        let mut list = Vec::with_capacity(models.len());
        for m in models {
            list.push(m.into_domain()?);
        }
        Ok(list)
    }
}
