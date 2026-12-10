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

use std::sync::{Arc, Mutex};

use tokio::sync::Notify;
use ymir_core::errors::Outcome;
use ymir_data::db::{SeaOrmUnitOfWorkFactory, UnitOfWorkFactoryTrait};
use ymir_module_loader::root_context::RootContext;
use ymir_module_loader::workers::BackgroundWorker;

use crate::data::factory::DataFactory;
use crate::data::sea_orm::SeaOrmDataFactory;
use crate::services::event_bus::EventBus;
use crate::services::event_bus::outbox::OutboxDispatcher;
use crate::services::event_bus::policy::RetryPolicy;
use crate::services::event_bus::worker::RetryWorker;
use crate::services::event_sink::{AsyncTelemetrySink, EventPipelineBuilder, EventSinkTrait};

/// The local event bus, unified multi-sink pipeline, and background delivery workers.
#[derive(Clone)]
pub struct AppContext {
    pub event_bus: Arc<EventBus>,
    pub event_sink: Arc<dyn EventSinkTrait>,
    pub outbox_dispatcher: OutboxDispatcher,
    pub retry_worker: RetryWorker,
    extra_workers: Arc<Mutex<Vec<Box<dyn BackgroundWorker>>>>,
}

impl AppContext {
    /// Builds the event bus, transactional outbox dispatcher, retry worker, and multi-sink pipeline.
    pub fn try_build(root: &RootContext, policy: Option<RetryPolicy>) -> Outcome<Self> {
        let policy = policy.unwrap_or_default();
        let factory: Arc<dyn DataFactory> = Arc::new(SeaOrmDataFactory::new(root.db.clone()));
        let uow_factory: Arc<dyn UnitOfWorkFactoryTrait> =
            Arc::new(SeaOrmUnitOfWorkFactory::new(root.db.clone()));

        let event_repo = factory.event_repository();
        let subscription_repo = factory.subscription_repository();
        let delivery_repo = factory.delivery_repository();
        let dlq_repo = factory.dlq_repository();
        let outbox_repo = factory.outbox_repository();

        let outbox_notify = Arc::new(Notify::new());
        let retry_notify = Arc::new(Notify::new());

        let event_bus = Arc::new(
            EventBus::new(
                event_repo.clone(),
                subscription_repo.clone(),
                delivery_repo.clone(),
                dlq_repo.clone(),
                policy.clone(),
                1024,
            )
            .with_node_identity(root.node_identity.clone())
            .with_outbox(factory.clone(), outbox_notify.clone()),
        );

        let outbox_dispatcher = OutboxDispatcher::new(
            factory,
            uow_factory,
            event_bus.broadcast_sender(),
            outbox_notify,
            retry_notify.clone(),
        );

        let local_bus_sink: Arc<dyn EventSinkTrait> = event_bus.clone();
        let mut pipeline = EventPipelineBuilder::build(
            &root.events_config,
            root.node_identity.clone(),
            Some(local_bus_sink),
            Some(outbox_repo),
        )?;
        let (async_sink, telemetry_worker) =
            AsyncTelemetrySink::open(pipeline.sink, AsyncTelemetrySink::DEFAULT_QUEUE_CAPACITY);
        pipeline.workers.push(Box::new(telemetry_worker));

        let retry_worker = RetryWorker::new(
            event_repo,
            subscription_repo,
            delivery_repo,
            dlq_repo,
            event_bus.dispatcher(),
            policy,
        )
        .with_notify(retry_notify);

        Ok(Self {
            event_bus,
            event_sink: Arc::new(async_sink),
            outbox_dispatcher,
            retry_worker,
            extra_workers: Arc::new(Mutex::new(pipeline.workers)),
        })
    }

    /// Panicking convenience wrapper when called after [`RootContext`] config validation.
    pub fn build(root: &RootContext, policy: Option<RetryPolicy>) -> Self {
        Self::try_build(root, policy).expect("valid events pipeline configuration")
    }

    /// Drains auxiliary sink workers (such as the Kafka outbox relay) once on boot.
    pub fn take_extra_workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        let Ok(mut guard) = self.extra_workers.lock() else {
            return Vec::new();
        };
        std::mem::take(&mut *guard)
    }
}
