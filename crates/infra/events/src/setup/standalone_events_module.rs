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

//! The sink pipeline of an agent that does not serve the bus.

use std::mem;
use std::sync::{Arc, Mutex};

use ymir_core::errors::Outcome;
use ymir_module_loader::{AgentModuleTrait, BackgroundWorker};

use crate::config::{EventNodeIdentity, EventsConfigTrait};
use crate::services::event_sink::{EventPipelineBuilder, EventSinkTrait};

/// The configured sinks without a local bus, and their workers (such as the Kafka relay).
pub struct StandaloneEventsModule {
    sink: Arc<dyn EventSinkTrait>,
    /// Handed over once on boot.
    workers: Mutex<Vec<Box<dyn BackgroundWorker>>>,
}

impl StandaloneEventsModule {
    /// Builds the pipeline from the events config, with no local bus and no outbox.
    pub fn compose(config: &impl EventsConfigTrait) -> Outcome<Self> {
        let config = config.events();
        config.validate()?;
        let node_identity = Arc::new(EventNodeIdentity::for_process(config));
        let pipeline = EventPipelineBuilder::build(config, node_identity, None, None)?;
        Ok(Self {
            sink: pipeline.sink,
            workers: Mutex::new(pipeline.workers),
        })
    }

    /// The sink handed out to every domain module of the agent.
    pub fn event_sink(&self) -> Arc<dyn EventSinkTrait> {
        self.sink.clone()
    }
}

impl AgentModuleTrait for StandaloneEventsModule {
    fn name(&self) -> &'static str {
        "events_pipeline"
    }

    fn workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        let mut workers = self
            .workers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        mem::take(&mut *workers)
    }
}
