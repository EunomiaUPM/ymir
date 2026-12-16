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

//! The anchors of the EU trusted lists: a worker that keeps what [`StoredTrustList::read`] gives
//! for the filter of the config section [`TRUST_LIST_SECTION`] as the system parameter
//! [`EU_LIST_KEY`], which reloads the anchors in use. It runs at boot, every day and when the
//! section changes; [`StoredTrustList::next_step`] says whether to read, clear or keep.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::broadcast::error::RecvError;
use tokio_util::sync::CancellationToken;
use ymir_core::errors::Outcome;
use ymir_core::types::Live;
use ymir_core::types::access::SYSTEM_USER_ID;
use ymir_events::EventBus;
use ymir_module_loader::BackgroundWorker;
use ymir_trust::{RefreshStep, StoredTrustList, TrustListConfig};

use crate::entities::Key;
use crate::services::parameters::ParameterStoreTrait;
use crate::system::listener::writes;
use crate::system::{EU_LIST_KEY, TRUST_LIST_SECTION, section_key, system_user};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone)]
pub struct TrustListWorker {
    bus: EventBus,
    params: Arc<dyn ParameterStoreTrait>,
    filter: Live<TrustListConfig>,
    /// Key of [`TRUST_LIST_SECTION`], whose writes trigger a refresh.
    section: String,
}

impl TrustListWorker {
    /// `filter` is the one added to the [`ConfigSections`](crate::ConfigSections) as [`TRUST_LIST_SECTION`].
    pub fn new(
        bus: EventBus,
        params: Arc<dyn ParameterStoreTrait>,
        filter: Live<TrustListConfig>,
    ) -> Outcome<Self> {
        let section = section_key(TRUST_LIST_SECTION)?.as_str().to_string();
        Ok(Self {
            bus,
            params,
            filter,
            section,
        })
    }

    /// Reads, clears or keeps the lists (`force` ignores the age of what is kept). Logs instead of
    /// failing: the anchors kept stay in use.
    async fn refresh(&self, force: bool) {
        let filter = self.filter.get();
        let stored = match self.stored().await {
            Ok(stored) => stored,
            Err(e) => {
                tracing::warn!(error = %e, "EU trusted list kept is not readable; reading it again");
                None
            }
        };
        let list = match StoredTrustList::next_step(stored.as_ref(), &filter, force) {
            RefreshStep::Keep => return,
            RefreshStep::Clear => StoredTrustList::cleared(&filter),
            RefreshStep::Read => match StoredTrustList::read(&filter, stored.as_ref()).await {
                Ok(list) => list,
                Err(e) => {
                    tracing::warn!(error = %e, "EU trusted lists not read; the anchors kept stay");
                    return;
                }
            },
        };
        let count = list.anchors.len();
        if count == 0 && filter.enabled {
            tracing::warn!("EU trusted lists: no service matches the filter; no anchors from them");
        }
        match self.save(&list).await {
            Ok(()) => tracing::info!(count, countries = ?filter.countries, "EU trusted lists kept"),
            Err(e) => {
                tracing::warn!(error = %e, "EU trusted lists not saved; the anchors kept stay")
            }
        }
    }

    async fn stored(&self) -> Outcome<Option<StoredTrustList>> {
        let found = self
            .params
            .batch(&system_user(), &[Key::new(EU_LIST_KEY)?])
            .await?;
        match found.into_iter().next() {
            None => Ok(None),
            Some(entry) => Ok(serde_json::from_value(entry.value).ok()),
        }
    }

    /// Creates or updates the parameter (audited; its event reloads the anchors).
    async fn save(&self, list: &StoredTrustList) -> Outcome<()> {
        let key = Key::new(EU_LIST_KEY)?;
        let value = serde_json::to_value(list)?;
        let description = "Anchors from the EU trusted lists";
        self.params
            .upsert(&system_user(), &key, value, description, SYSTEM_USER_ID)
            .await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl BackgroundWorker for TrustListWorker {
    fn name(&self) -> &'static str {
        "trust-eu-lists"
    }

    async fn run(self: Box<Self>, token: CancellationToken) -> Outcome<()> {
        let mut receiver = self.bus.subscribe();
        self.refresh(false).await;
        let mut daily = tokio::time::interval(DAY);
        daily.tick().await;
        loop {
            tokio::select! {
                _ = token.cancelled() => return Ok(()),
                _ = daily.tick() => self.refresh(true).await,
                received = receiver.recv() => match received {
                    // The section is in use before its event leaves (`ConfigSections::edit`).
                    Ok(envelope) if writes(&envelope, &self.section, false) => self.refresh(false).await,
                    Ok(_) => {}
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => {
                        token.cancelled().await;
                        return Ok(());
                    }
                },
            }
        }
    }
}
