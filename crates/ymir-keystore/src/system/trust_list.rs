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

//! The anchors of the EU trusted lists: a worker that reads the LOTL and the lists of the countries
//! of the filter (`TrustListConfig`, runtime config) and keeps the granted services of the chosen
//! types as the system parameter [`EU_LIST_KEY`], which reloads the anchors in use. It runs at
//! boot (when what is kept is older than a day or of another filter), every day and when the
//! runtime config changes.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::error::RecvError;
use tokio_util::sync::CancellationToken;
use ymir_config::live::LiveView;
use ymir_config::types::TrustListConfig;
use ymir_core::client::ClientTrait;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::access::SYSTEM_USER_ID;
use ymir_core::client::http_client;
use ymir_events::EventBus;
use ymir_module_loader::BackgroundWorker;
use ymir_trust::AnchorEntry;
use ymir_trust::trustlist::{self, TrustList};

use crate::system::EU_LIST_KEY;
use crate::system::listener::writes;
use crate::system::system_user;
use crate::entities::Key;
use crate::system::LIVE_KEY;
use crate::services::parameters::ParameterStoreTrait;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// What [`EU_LIST_KEY`] keeps.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StoredTrustList {
    pub source: String,
    pub fetched_at: DateTime<Utc>,
    pub filter: TrustListConfig,
    pub lists: Vec<ListInfo>,
    pub anchors: Vec<AnchorEntry>,
}

/// One national list as last read.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ListInfo {
    pub country: String,
    pub url: String,
    pub sequence: Option<u64>,
    pub issued: Option<String>,
    pub next_update: Option<String>,
    pub anchors: usize,
}

/// One national list as just read, with the anchors it gives.
struct CountryList {
    info: ListInfo,
    anchors: Vec<AnchorEntry>,
}

#[derive(Clone)]
pub struct TrustListWorker {
    bus: EventBus,
    params: Arc<dyn ParameterStoreTrait>,
    filter: LiveView<TrustListConfig>,
}

impl TrustListWorker {
    pub fn new(bus: EventBus, params: Arc<dyn ParameterStoreTrait>, filter: LiveView<TrustListConfig>) -> Self {
        Self { bus, params, filter }
    }

    /// Reads the lists again unless what is kept is of this filter and younger than a day (`force`
    /// ignores the age). Logs instead of failing: the anchors kept stay in use.
    async fn refresh(&self, force: bool) {
        let filter = self.filter.get();
        if !filter.enabled {
            return;
        }
        let stored = match self.stored().await {
            Ok(stored) => stored,
            Err(e) => {
                tracing::warn!(error = %e, "EU trusted list kept is not readable; reading it again");
                None
            }
        };
        if let Some(s) = &stored {
            let young = Utc::now().signed_duration_since(s.fetched_at).to_std().map(|age| age < DAY).unwrap_or(false);
            if s.filter == filter && (young && !force) {
                return;
            }
        }
        match self.read_lists(&filter, stored.as_ref()).await {
            Ok(list) => {
                let count = list.anchors.len();
                if count == 0 {
                    tracing::warn!("EU trusted lists: no service matches the filter; no anchors from them");
                }
                match self.save(&list).await {
                    Ok(()) => tracing::info!(count, countries = ?filter.countries, "EU trusted lists read"),
                    Err(e) => tracing::warn!(error = %e, "EU trusted lists not saved; the anchors kept stay"),
                }
            }
            Err(e) => tracing::warn!(error = %e, "EU trusted lists not read; the anchors kept stay"),
        }
    }

    /// The LOTL, then each country's list; a country that fails keeps what it had.
    async fn read_lists(&self, filter: &TrustListConfig, stored: Option<&StoredTrustList>) -> Outcome<StoredTrustList> {
        let lotl = trustlist::parse(&fetch(&filter.lotl_url).await?)?;
        let mut lists = Vec::new();
        let mut anchors = Vec::new();
        for country in &filter.countries {
            let read = match lotl.pointer(country) {
                Some(pointer) => self.read_country(pointer.url.clone(), filter).await,
                None => Err(Errors::missing_resource(country.clone(), format!("The LOTL has no list for {country}"))),
            };
            match read {
                Ok(country_list) => {
                    lists.push(country_list.info);
                    anchors.extend(country_list.anchors);
                }
                Err(e) => {
                    tracing::warn!(error = %e, country = %country, "Trusted list not read; keeping the previous one");
                    if let Some(s) = stored {
                        lists.extend(s.lists.iter().filter(|l| l.country == *country).cloned());
                        anchors.extend(s.anchors.iter().filter(|a| a.country.as_deref() == Some(country)).cloned());
                    }
                }
            }
        }
        Ok(StoredTrustList { source: filter.lotl_url.clone(), fetched_at: Utc::now(), filter: filter.clone(), lists, anchors })
    }

    async fn read_country(&self, url: String, filter: &TrustListConfig) -> Outcome<CountryList> {
        let list: TrustList = trustlist::parse(&fetch(&url).await?)?;
        let anchors = list.anchors(&filter.service_types, &filter.providers);
        let info = ListInfo {
            country: list.country.clone(),
            url,
            sequence: list.sequence,
            issued: list.issued.clone(),
            next_update: list.next_update.clone(),
            anchors: anchors.len(),
        };
        Ok(CountryList { info, anchors })
    }

    async fn stored(&self) -> Outcome<Option<StoredTrustList>> {
        let found = self.params.batch(&system_user(), &[Key::new(EU_LIST_KEY)?]).await?;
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
        self.params.upsert(&system_user(), &key, value, description, SYSTEM_USER_ID).await?;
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
                    // The runtime config is in use before its event leaves (`LiveConfig::edit`).
                    Ok(envelope) if writes(&envelope, LIVE_KEY, false) => self.refresh(false).await,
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

async fn fetch(url: &str) -> Outcome<Vec<u8>> {
    let response = http_client().get(url, None).await?;
    if !response.status().is_success() {
        return Err(Errors::read(url, format!("{url} answered {}", response.status())));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|e| Errors::read(url, format!("{url} not read")).with_source(e))?;
    Ok(bytes.to_vec())
}
