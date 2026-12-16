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

use std::sync::Arc;

use ymir_data::repo::sea_orm::Executor;

use super::subscription::ActiveSubscriptionsCache;
use crate::data::DataFactoryTrait;
use crate::data::repo::sea_orm::{
    SeaOrmDeadLetterRepo, SeaOrmDeliveryRepo, SeaOrmEventRepo, SeaOrmOutboxRepo,
    SeaOrmSubscriptionRepo,
};
use crate::data::repo::traits::{
    EventDeadLetterRepoTrait, EventDeliveryRepoTrait, EventOutboxRepoTrait, EventStoreRepoTrait,
    EventSubscriptionRepoTrait,
};

/// Data factory over SeaORM repositories sharing one executor and the subscription cache.
#[derive(Clone)]
pub struct SeaOrmDataFactory {
    db: Executor,
    active_cache: ActiveSubscriptionsCache,
}

impl SeaOrmDataFactory {
    pub fn new(db: impl Into<Executor>) -> Self {
        Self {
            db: db.into(),
            active_cache: ActiveSubscriptionsCache::default(),
        }
    }
}

impl DataFactoryTrait for SeaOrmDataFactory {
    fn event_repository(&self) -> Arc<dyn EventStoreRepoTrait> {
        Arc::new(SeaOrmEventRepo::new(self.db.clone()))
    }

    fn subscription_repository(&self) -> Arc<dyn EventSubscriptionRepoTrait> {
        Arc::new(SeaOrmSubscriptionRepo::with_cache(
            self.db.clone(),
            self.active_cache.clone(),
        ))
    }

    fn delivery_repository(&self) -> Arc<dyn EventDeliveryRepoTrait> {
        Arc::new(SeaOrmDeliveryRepo::new(self.db.clone()))
    }

    fn dlq_repository(&self) -> Arc<dyn EventDeadLetterRepoTrait> {
        Arc::new(SeaOrmDeadLetterRepo::new(self.db.clone()))
    }

    fn outbox_repository(&self) -> Arc<dyn EventOutboxRepoTrait> {
        Arc::new(SeaOrmOutboxRepo::new(self.db.clone()))
    }

    fn scoped(&self, exec: &Executor) -> Arc<dyn DataFactoryTrait> {
        Arc::new(Self {
            db: exec.clone(),
            active_cache: self.active_cache.clone(),
        })
    }
}
