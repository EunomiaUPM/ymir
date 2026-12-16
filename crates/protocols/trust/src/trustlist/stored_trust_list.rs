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

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ymir_core::errors::{Errors, Outcome};

use super::{ListInfo, RefreshStep, TrustList, TrustListConfig};
use crate::anchors::AnchorEntry;
use crate::fetch::fetch;

/// How long what is read holds before it is read again.
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// What the keystore keeps of the EU trusted lists: the filter they were read with, each national
/// list and the anchors they gave.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StoredTrustList {
    pub source: String,
    pub fetched_at: DateTime<Utc>,
    pub filter: TrustListConfig,
    pub lists: Vec<ListInfo>,
    pub anchors: Vec<AnchorEntry>,
}

impl StoredTrustList {
    /// No lists and no anchors, as of `filter` (when the lists are off).
    pub fn cleared(filter: &TrustListConfig) -> Self {
        Self {
            source: filter.lotl_url.clone(),
            fetched_at: Utc::now(),
            filter: filter.clone(),
            lists: Vec::new(),
            anchors: Vec::new(),
        }
    }

    /// Read again unless `stored` is of this filter and younger than a day (`force` ignores the
    /// age); with the lists off, clear what still gives anchors.
    pub fn next_step(stored: Option<&Self>, filter: &TrustListConfig, force: bool) -> RefreshStep {
        if !filter.enabled {
            return match stored {
                Some(s) if !s.anchors.is_empty() => RefreshStep::Clear,
                _ => RefreshStep::Keep,
            };
        }
        match stored {
            Some(s) if s.filter == *filter && !force && s.is_young() => RefreshStep::Keep,
            _ => RefreshStep::Read,
        }
    }

    /// The LOTL of `filter`, then each country's list. A country that fails keeps what `previous`
    /// had of it, if `previous` chose services the same way; otherwise it gives no anchors.
    pub async fn read(
        filter: &TrustListConfig,
        previous: Option<&StoredTrustList>,
    ) -> Outcome<Self> {
        let lotl = TrustList::parse(&fetch(&filter.lotl_url).await?)?;
        let kept = previous.filter(|p| p.filter.selects_like(filter));
        let mut lists = Vec::new();
        let mut anchors = Vec::new();
        for country in &filter.countries {
            let read = match lotl.pointer(country) {
                Some(pointer) => read_country(country, pointer.url.clone(), filter).await,
                None => Err(Errors::missing_resource(
                    country.clone(),
                    format!("The LOTL has no list for {country}"),
                )),
            };
            match read {
                Ok(country_list) => {
                    lists.push(country_list.info);
                    anchors.extend(country_list.anchors);
                }
                Err(e) => {
                    tracing::warn!(error = %e, country = %country, kept = kept.is_some(), "Trusted list not read");
                    if let Some(p) = kept {
                        lists.extend(p.lists.iter().filter(|l| l.country == *country).cloned());
                        anchors.extend(
                            p.anchors
                                .iter()
                                .filter(|a| a.country.as_deref() == Some(country))
                                .cloned(),
                        );
                    }
                }
            }
        }
        Ok(Self {
            source: filter.lotl_url.clone(),
            fetched_at: Utc::now(),
            filter: filter.clone(),
            lists,
            anchors,
        })
    }

    fn is_young(&self) -> bool {
        Utc::now()
            .signed_duration_since(self.fetched_at)
            .to_std()
            .is_ok_and(|age| age < DAY)
    }
}

/// One national list as just read, with the anchors it gives.
struct CountryList {
    info: ListInfo,
    anchors: Vec<AnchorEntry>,
}

/// The list at `url`, refused unless it is the one of `country`.
async fn read_country(
    country: &str,
    url: String,
    filter: &TrustListConfig,
) -> Outcome<CountryList> {
    let list = TrustList::parse(&fetch(&url).await?)?;
    if list.country != country {
        return Err(Errors::security(format!(
            "The list at {url} is of {}, not of {country}",
            list.country
        )));
    }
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
