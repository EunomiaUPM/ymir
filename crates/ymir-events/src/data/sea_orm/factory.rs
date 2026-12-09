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

//! SeaORM data factory.

use std::sync::{Arc, RwLock};
use std::time::Instant;

use ymir_data::db::Executor;

use crate::data::factory::DataFactory;
use crate::data::repo::{
    EventDeadLetterRepo, EventDeliveryRepo, EventOutboxRepo, EventStoreRepo, EventSubscriptionRepo,
};
use crate::data::sea_orm::repos::{
    SeaOrmDeadLetterRepo, SeaOrmDeliveryRepo, SeaOrmEventRepo, SeaOrmOutboxRepo,
    SeaOrmSubscriptionRepo,
};
use crate::entities::subscription::SubscriptionRecord;

type ActiveSubsCache = Arc<RwLock<Option<(Instant, Vec<SubscriptionRecord>)>>>;

/// Data factory over SeaORM repositories sharing one executor and subscription cache.
#[derive(Clone)]
pub struct SeaOrmDataFactory {
    db: Executor,
    active_cache: ActiveSubsCache,
}

impl SeaOrmDataFactory {
    pub fn new(db: impl Into<Executor>) -> Self {
        Self {
            db: db.into(),
            active_cache: Arc::new(RwLock::new(None)),
        }
    }
}

impl DataFactory for SeaOrmDataFactory {
    fn event_repository(&self) -> Arc<dyn EventStoreRepo> {
        Arc::new(SeaOrmEventRepo::new(self.db.clone()))
    }

    fn subscription_repository(&self) -> Arc<dyn EventSubscriptionRepo> {
        Arc::new(SeaOrmSubscriptionRepo::with_cache(
            self.db.clone(),
            self.active_cache.clone(),
        ))
    }

    fn delivery_repository(&self) -> Arc<dyn EventDeliveryRepo> {
        Arc::new(SeaOrmDeliveryRepo::new(self.db.clone()))
    }

    fn dlq_repository(&self) -> Arc<dyn EventDeadLetterRepo> {
        Arc::new(SeaOrmDeadLetterRepo::new(self.db.clone()))
    }

    fn outbox_repository(&self) -> Arc<dyn EventOutboxRepo> {
        Arc::new(SeaOrmOutboxRepo::new(self.db.clone()))
    }

    fn scoped(&self, exec: &Executor) -> Arc<dyn DataFactory> {
        Arc::new(Self {
            db: exec.clone(),
            active_cache: self.active_cache.clone(),
        })
    }
}
