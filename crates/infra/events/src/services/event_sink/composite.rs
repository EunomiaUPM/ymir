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

//! Multi-sink event pipeline: normalizes node identity and fans out across configured sinks.

use std::sync::{Arc, LazyLock};

#[cfg(feature = "kafka")]
use crate::config::KafkaFailureMode;
use crate::config::{EventNodeIdentity, EventsConfig};
use async_trait::async_trait;
use opentelemetry::metrics::Counter;
use opentelemetry::{KeyValue, global};
use tracing::warn;
use ymir_core::errors::{Errors, Outcome};
#[cfg(feature = "sea-orm")]
use ymir_data::repo::sea_orm::UnitOfWork;
use ymir_module_loader::BackgroundWorker;

use crate::data::repo::traits::EventOutboxRepoTrait;
use crate::entities::EventEnvelope;
#[cfg(feature = "sea-orm")]
use crate::services::event_sink::CommitBuffer;
use crate::services::event_sink::EventSinkTrait;
use crate::services::event_sink::NoopEventSink;
use crate::services::event_sink::OtlpEventSink;
use crate::services::event_sink::RemoteBusSink;
use crate::services::event_sink::TracingJsonSink;

#[cfg(feature = "kafka")]
use crate::services::event_sink::{
    KafkaEventSink, KafkaOutboxWorker, KafkaProducerTrait, RdkafkaProducerAdapter,
};

static SINK_FAILURES: LazyLock<Counter<u64>> = LazyLock::new(|| {
    global::meter("events")
        .u64_counter("events.sink.failures")
        .build()
});

#[derive(Clone)]
struct RegisteredSink {
    name: &'static str,
    critical: bool,
    sink: Arc<dyn EventSinkTrait>,
}

/// Stamps node identity once on every envelope and fans out to configured sinks.
#[derive(Clone)]
pub struct CompositeEventSink {
    node_identity: Arc<EventNodeIdentity>,
    sinks: Vec<RegisteredSink>,
}

impl CompositeEventSink {
    /// Creates an empty pipeline bound to the process [`EventNodeIdentity`].
    pub fn new(node_identity: Arc<EventNodeIdentity>) -> Self {
        Self {
            node_identity,
            sinks: Vec::new(),
        }
    }

    /// Registers a required local durability sink whose failure propagates to the caller.
    pub fn add_critical_sink(&mut self, name: &'static str, sink: Arc<dyn EventSinkTrait>) {
        self.sinks.push(RegisteredSink {
            name,
            critical: true,
            sink,
        });
    }

    /// Registers an auxiliary observability or broker sink (failures are logged and metered).
    pub fn add_sink(&mut self, name: &'static str, sink: Arc<dyn EventSinkTrait>) {
        self.sinks.push(RegisteredSink {
            name,
            critical: false,
            sink,
        });
    }

    /// Sends `envelopes` to every sink; the first critical failure is returned, the rest logged.
    async fn fan_out(&self, mut envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        if envelopes.is_empty() {
            return Ok(());
        }
        let snapshot = self.node_identity.snapshot();
        for envelope in &mut envelopes {
            envelope.apply_node_identity(&snapshot);
        }
        let count = envelopes.len() as u64;
        let mut first_critical: Option<Errors> = None;
        for entry in &self.sinks {
            let Err(err) = entry.sink.emit_envelopes(envelopes.clone()).await else {
                continue;
            };
            SINK_FAILURES.add(count, &[KeyValue::new("sink", entry.name)]);
            if !entry.critical {
                warn!(sink = entry.name, count, error = ?err, "Non-critical event sink failed");
            } else if first_critical.is_none() {
                first_critical = Some(err);
            }
        }
        first_critical.map_or(Ok(()), Err)
    }
}

#[async_trait]
impl EventSinkTrait for CompositeEventSink {
    async fn emit_envelope(&self, envelope: EventEnvelope) -> Outcome<()> {
        self.fan_out(vec![envelope]).await
    }

    async fn emit_envelopes(&self, envelopes: Vec<EventEnvelope>) -> Outcome<()> {
        self.fan_out(envelopes).await
    }

    /// The sinks that can join `uow` write in it, the other critical ones at once, and the
    /// non-critical ones after the commit; `None` when none can join it.
    #[cfg(feature = "sea-orm")]
    fn within(&self, uow: &UnitOfWork) -> Option<Arc<dyn EventSinkTrait>> {
        uow.executor()?;
        let mut in_transaction = Vec::new();
        let mut after_commit = Vec::new();
        let mut any_joined = false;
        for entry in &self.sinks {
            match entry.sink.within(uow) {
                Some(sink) => {
                    any_joined = true;
                    in_transaction.push(RegisteredSink {
                        name: entry.name,
                        critical: entry.critical,
                        sink,
                    });
                }
                None if entry.critical => in_transaction.push(entry.clone()),
                None => after_commit.push(entry.clone()),
            }
        }
        if !any_joined {
            return None;
        }
        if !after_commit.is_empty() {
            let buffer = self.after_commit(uow, after_commit);
            in_transaction.push(RegisteredSink {
                name: "after_commit",
                critical: false,
                sink: Arc::new(buffer),
            });
        }
        Some(Arc::new(Self {
            node_identity: self.node_identity.clone(),
            sinks: in_transaction,
        }))
    }
}

#[cfg(feature = "sea-orm")]
impl CompositeEventSink {
    /// A buffer that fans out to `sinks`, in the background, what `uow` holds once it commits.
    fn after_commit(&self, uow: &UnitOfWork, sinks: Vec<RegisteredSink>) -> CommitBuffer {
        let later = Self {
            node_identity: self.node_identity.clone(),
            sinks,
        };
        CommitBuffer::new(uow, move |envelopes| {
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                runtime.spawn(async move { later.fan_out(envelopes).await });
            }
        })
    }
}

/// Composed sink plus optional background workers (e.g. Kafka outbox relay).
pub struct BuiltEventPipeline {
    pub sink: Arc<dyn EventSinkTrait>,
    pub workers: Vec<Box<dyn BackgroundWorker>>,
}

/// Constructs [`CompositeEventSink`] strictly from [`EventsConfig`] and runtime dependencies.
pub struct EventPipelineBuilder;

impl EventPipelineBuilder {
    /// Builds the configured sink pipeline without failing when optional exporters are off.
    pub fn build(
        config: &EventsConfig,
        node_identity: Arc<EventNodeIdentity>,
        local_bus: Option<Arc<dyn EventSinkTrait>>,
        outbox_repo: Option<Arc<dyn EventOutboxRepoTrait>>,
    ) -> Outcome<BuiltEventPipeline> {
        config.validate()?;

        let mut composite = CompositeEventSink::new(node_identity);
        let mut workers: Vec<Box<dyn BackgroundWorker>> = Vec::new();

        if config.local_store.should_enable(local_bus.is_some())
            && let Some(bus) = local_bus
        {
            composite.add_critical_sink("local_store", bus);
        }

        if config.otlp.enabled
            && let Some(otlp_sink) = OtlpEventSink::from_global(&config.otlp)
        {
            composite.add_sink("otlp", Arc::new(otlp_sink));
        }

        if config.stdout_json.enabled {
            composite.add_sink(
                "stdout_json",
                Arc::new(TracingJsonSink::new(config.stdout_json.clone())),
            );
        }

        if config.remote_bus.enabled {
            let remote = RemoteBusSink::new(config.remote_bus.clone())?;
            composite.add_sink("remote_bus", Arc::new(remote));
        }

        if config.kafka.enabled {
            Self::attach_kafka(config, &mut composite, &mut workers, outbox_repo)?;
        }

        let sink: Arc<dyn EventSinkTrait> = if composite.sinks.is_empty() {
            Arc::new(NoopEventSink)
        } else {
            Arc::new(composite)
        };

        Ok(BuiltEventPipeline { sink, workers })
    }

    #[cfg(feature = "kafka")]
    fn attach_kafka(
        config: &EventsConfig,
        composite: &mut CompositeEventSink,
        workers: &mut Vec<Box<dyn BackgroundWorker>>,
        outbox_repo: Option<Arc<dyn EventOutboxRepoTrait>>,
    ) -> Outcome<()> {
        let relay = config.kafka.failure_mode == KafkaFailureMode::OutboxRelay;
        if relay && outbox_repo.is_none() {
            return Err(Errors::validation(
                "events.kafka.failure_mode is outbox_relay, but this process has no outbox store \
                 (a standalone pipeline); use best_effort_with_metrics",
            ));
        }
        let producer: Arc<dyn KafkaProducerTrait> =
            Arc::new(RdkafkaProducerAdapter::from_config(&config.kafka)?);
        let sink = KafkaEventSink::with_producer(
            config.kafka.clone(),
            producer.clone(),
            outbox_repo.clone(),
        );
        composite.add_sink("kafka", Arc::new(sink));
        if relay && let Some(repo) = outbox_repo {
            workers.push(Box::new(KafkaOutboxWorker::with_producer(
                producer,
                repo,
                KafkaOutboxWorker::POLL_INTERVAL,
                KafkaOutboxWorker::MAX_ATTEMPTS,
            )));
        }
        Ok(())
    }

    #[cfg(not(feature = "kafka"))]
    fn attach_kafka(
        _: &EventsConfig,
        _: &mut CompositeEventSink,
        _: &mut Vec<Box<dyn BackgroundWorker>>,
        _: Option<Arc<dyn EventOutboxRepoTrait>>,
    ) -> Outcome<()> {
        Err(Errors::validation(
            "events.kafka.enabled is true, but ymir-events was compiled without the 'kafka' feature",
        ))
    }
}
