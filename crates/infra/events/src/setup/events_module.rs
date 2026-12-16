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

//! The bus as a module: its pipeline, API, workers and migrations.

use std::mem;
use std::sync::{Arc, Mutex};

use axum::Router;
use sea_orm_migration::MigrationTrait;
use tokio::sync::Notify;
use ymir_core::errors::Outcome;
use ymir_data::repo::sea_orm::{SeaOrmUnitOfWorkFactory, UnitOfWorkFactoryTrait};
use ymir_module_loader::{AgentModuleTrait, BackgroundWorker, RootContext};
use ymir_oauth::token_validator::OauthTokenValidatorTrait;

use crate::SERVICE_NAME;
use crate::config::{EventNodeIdentity, EventsConfigTrait};
use crate::data::DataFactoryTrait;
use crate::data::migrations::get_events_migrations;
use crate::data::repo::sea_orm::SeaOrmDataFactory;
use crate::http::EventsHttpRouter;
use crate::services::event_bus::{EventBus, PendingEventsWorker, RetryPolicy, RetryWorker};
use crate::services::event_sink::{AsyncTelemetrySink, EventPipelineBuilder, EventSinkTrait};

/// Messages the in-process broadcast keeps for a slow listener.
const BROADCAST_CAPACITY: usize = 1024;

/// The local bus with its outbox, the sink pipeline in front of it, the pending-events and webhook
/// retry workers, and the API.
pub struct EventsModule {
    bus: Arc<EventBus>,
    sink: Arc<dyn EventSinkTrait>,
    pending_events_worker: PendingEventsWorker,
    retry_worker: RetryWorker,
    /// Workers of the pipeline (telemetry flush, Kafka relay), handed over once on boot.
    pipeline_workers: Mutex<Vec<Box<dyn BackgroundWorker>>>,
    validator: Arc<dyn OauthTokenValidatorTrait>,
    node_identity: Arc<EventNodeIdentity>,
}

impl EventsModule {
    /// Builds the bus (with its outbox), sink pipeline and workers on the shared database, after
    /// checking the `events` section of `config`.
    pub fn compose(root: &RootContext, config: &impl EventsConfigTrait) -> Outcome<Self> {
        let config = config.events();
        config.validate()?;
        let node_identity = Arc::new(EventNodeIdentity::for_process(config));
        let policy = RetryPolicy::default();
        let factory: Arc<dyn DataFactoryTrait> = Arc::new(SeaOrmDataFactory::new(root.db.clone()));
        let units: Arc<dyn UnitOfWorkFactoryTrait> =
            Arc::new(SeaOrmUnitOfWorkFactory::new(root.db.clone()));
        let event_repo = factory.event_repository();
        let subscription_repo = factory.subscription_repository();
        let delivery_repo = factory.delivery_repository();
        let dlq_repo = factory.dlq_repository();
        let pending_events_wake = Arc::new(Notify::new());
        let retry_wake = Arc::new(Notify::new());

        let bus = Arc::new(
            EventBus::new(
                event_repo.clone(),
                subscription_repo.clone(),
                delivery_repo.clone(),
                dlq_repo.clone(),
                policy.clone(),
                BROADCAST_CAPACITY,
            )
            .with_node_identity(node_identity.clone())
            .with_outbox(factory.clone(), pending_events_wake.clone()),
        );
        let pending_events_worker = PendingEventsWorker::new(
            factory.clone(),
            units,
            bus.broadcast_sender(),
            pending_events_wake,
            retry_wake.clone(),
        );
        let local_bus: Arc<dyn EventSinkTrait> = bus.clone();
        let pipeline = EventPipelineBuilder::build(
            config,
            node_identity.clone(),
            Some(local_bus),
            Some(factory.outbox_repository()),
        )?;
        let pipeline =
            AsyncTelemetrySink::wrap(pipeline, AsyncTelemetrySink::DEFAULT_QUEUE_CAPACITY);
        let retry_worker = RetryWorker::new(
            event_repo,
            subscription_repo,
            delivery_repo,
            dlq_repo,
            bus.dispatcher(),
            policy,
        )
        .with_notify(retry_wake);

        Ok(Self {
            bus,
            sink: pipeline.sink,
            pending_events_worker,
            retry_worker,
            pipeline_workers: Mutex::new(pipeline.workers),
            validator: root.validator.clone(),
            node_identity,
        })
    }

    /// Local bus handle (in-process SSE stream and webhook dispatcher).
    pub fn event_bus(&self) -> EventBus {
        (*self.bus).clone()
    }

    /// Identity of the node stamped on every event; whoever resolves the participant DID sets it.
    pub fn node_identity(&self) -> Arc<EventNodeIdentity> {
        self.node_identity.clone()
    }

    /// Canonical multi-sink handle handed out to every domain module.
    pub fn event_sink(&self) -> Arc<dyn EventSinkTrait> {
        self.sink.clone()
    }

    /// Return all SeaORM database migrations for the events bus, read states and outbox.
    pub fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        get_events_migrations()
    }
}

impl AgentModuleTrait for EventsModule {
    fn name(&self) -> &'static str {
        SERVICE_NAME
    }

    fn migrations(&self) -> Vec<Box<dyn MigrationTrait>> {
        Self::migrations()
    }

    fn http(&self) -> Option<(String, Router)> {
        let router =
            EventsHttpRouter::build(self.bus.clone(), self.sink.clone(), self.validator.clone());
        Some((format!("/api/v1/{SERVICE_NAME}"), router))
    }

    fn workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        let mut workers: Vec<Box<dyn BackgroundWorker>> = vec![
            Box::new(self.pending_events_worker.clone()),
            Box::new(self.retry_worker.clone()),
        ];
        let mut pipeline = self
            .pipeline_workers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        workers.extend(mem::take(&mut *pipeline));
        workers
    }
}
