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

//! Reacting to a change of a system parameter: a worker on the event bus that runs an action each
//! time the keystore audits a write of one key. The event says that something changed, never the
//! value; the action reads what it needs.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio::sync::broadcast::error::RecvError;
use tokio_util::sync::CancellationToken;
use ymir_core::errors::Outcome;
use ymir_events::{EventBus, EventBusTrait};
use ymir_module_loader::workers::BackgroundWorker;

type Action = Arc<dyn Fn() -> Pin<Box<dyn Future<Output = Outcome<()>> + Send>> + Send + Sync>;

/// Runs `action` when the parameter `key` is created or updated (and deleted, if asked).
#[derive(Clone)]
pub struct KeystoreListener {
    name: &'static str,
    bus: EventBus,
    key: String,
    action: Action,
    on_delete: bool,
}

impl KeystoreListener {
    pub fn new<F, Fut>(name: &'static str, bus: EventBus, key: &str, action: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Outcome<()>> + Send + 'static,
    {
        Self {
            name,
            bus,
            key: key.to_string(),
            action: Arc::new(move || Box::pin(action())),
            on_delete: false,
        }
    }

    /// Also runs when the parameter is deleted.
    pub fn also_on_delete(mut self) -> Self {
        self.on_delete = true;
        self
    }
}

#[async_trait::async_trait]
impl BackgroundWorker for KeystoreListener {
    fn name(&self) -> &'static str {
        self.name
    }

    async fn run(self: Box<Self>, token: CancellationToken) -> Outcome<()> {
        // TODO (phase 6): the bus is this process's; changes made in another process never get here.
        let mut receiver = EventBusTrait::subscribe(&self.bus);
        loop {
            let received = tokio::select! {
                _ = token.cancelled() => return Ok(()),
                received = receiver.recv() => received,
            };
            let envelope = match received {
                Ok(envelope) => envelope,
                // Missed events: the action reads the current state, so one run covers them.
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => {
                    token.cancelled().await;
                    return Ok(());
                }
            };
            let topic = envelope.topic.to_string();
            let written = topic == "keystore_parameters:created"
                || topic == "keystore_parameters:updated"
                || (self.on_delete && topic == "keystore_parameters:deleted");
            let ours = envelope.payload.get("name").and_then(|n| n.as_str()) == Some(self.key.as_str());
            if written && ours {
                tracing::info!(key = %self.key, worker = self.name, "Keystore change, reacting");
                if let Err(e) = (self.action)().await {
                    tracing::warn!(error = %e, key = %self.key, worker = self.name, "Reaction failed");
                }
            }
        }
    }
}
