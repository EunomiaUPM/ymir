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

//! The agent's runtime config ([`Live`]), kept as the system parameter [`LIVE_KEY`] and served
//! under `{api}/keystore/live` (root only). Each write is audited like any parameter.

use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use ymir_config::live::Live;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::access::{RoleTrait, UserInfo};

use crate::system::system_user;
use crate::entities::{EditParameterCommand, NewParameterCommand};
use crate::entities::Key;
use crate::entities::Version;
use crate::services::parameters::ParameterStoreTrait;

/// Key of the runtime config among the system parameters.
pub const LIVE_KEY: &str = "/config/live";

/// What `GET` answers: the value in use and, once saved, its version.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiveConfigView<T> {
    pub value: T,
    /// `None` while it is still the one from the config file.
    pub version: Option<u64>,
}

/// What `PUT` takes: the whole value and the version it replaces (`None` the first time).
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiveConfigEdit<T> {
    pub value: T,
    #[serde(default)]
    pub expected_version: Option<u64>,
}

/// Reads and writes `T` as the system parameter [`LIVE_KEY`], keeping `live` in step.
pub struct LiveConfig<T: 'static> {
    live: Live<T>,
    params: Arc<dyn ParameterStoreTrait>,
    validate: fn(&T) -> Outcome<()>,
}

impl<T: 'static> Clone for LiveConfig<T> {
    fn clone(&self) -> Self {
        Self {
            live: self.live,
            params: self.params.clone(),
            validate: self.validate,
        }
    }
}

impl<T> LiveConfig<T>
where
    T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
{
    pub fn new(
        live: Live<T>,
        params: Arc<dyn ParameterStoreTrait>,
        validate: fn(&T) -> Outcome<()>,
    ) -> Self {
        Self { live, params, validate }
    }

    /// At boot: the saved value when there is one that reads and validates, else `fallback`.
    pub async fn saved_or(
        params: &dyn ParameterStoreTrait,
        validate: fn(&T) -> Outcome<()>,
        fallback: T,
    ) -> T {
        match Self::saved(params).await {
            Ok(Some(saved)) => match validate(&saved.value) {
                Ok(()) => saved.value,
                Err(e) => {
                    tracing::warn!(error = %e, "Saved runtime config is not valid; using the config file");
                    fallback
                }
            },
            Ok(None) => fallback,
            Err(e) => {
                tracing::warn!(error = %e, "Saved runtime config not read; using the config file");
                fallback
            }
        }
    }

    async fn saved(params: &dyn ParameterStoreTrait) -> Outcome<Option<Saved<T>>> {
        let key = Key::new(LIVE_KEY)?;
        let found = params.batch(&system_user(), &[key]).await?;
        let Some(entry) = found.into_iter().next() else {
            return Ok(None);
        };
        let value = serde_json::from_value(entry.value).map_err(|e| {
            Errors::format(BadFormat::Received, "Saved runtime config does not read").with_source(e)
        })?;
        Ok(Some(Saved { value, version: entry.metadata.version }))
    }

    pub async fn view(&self, user: &UserInfo) -> Outcome<LiveConfigView<T>> {
        user.require_root()?;
        let version = Self::saved(&*self.params).await?.map(|saved| saved.version.value());
        Ok(LiveConfigView {
            value: (*self.live.load()).clone(),
            version,
        })
    }

    /// Validates, puts the new value in use and saves it; answers its version. In use first, so
    /// whoever reacts to the save's audit event reads the new value; back to the old one when the
    /// save fails (a stale `expected_version` among them).
    pub async fn edit(&self, user: &UserInfo, edit: LiveConfigEdit<T>) -> Outcome<u64> {
        user.require_root()?;
        (self.validate)(&edit.value)?;
        let key = Key::new(LIVE_KEY)?;
        let value = serde_json::to_value(&edit.value)?;
        let previous = (*self.live.load()).clone();
        self.live.store(edit.value);
        let description = Some("Runtime config".to_string());
        let saved = match edit.expected_version {
            None => {
                let cmd = NewParameterCommand { key, value, description };
                self.params.create(&system_user(), &cmd).await.map(|entry| entry.metadata.version)
            }
            Some(expected) => {
                let cmd = EditParameterCommand { value, expected_version: Version::new(expected), description };
                self.params.update(&system_user(), &key, &cmd, user.id()).await
            }
        };
        let version = match saved {
            Ok(version) => version,
            Err(e) => {
                self.live.store(previous);
                return Err(e);
            }
        };
        // TODO (phase 6): only this process changes; with several processes the others keep the old
        // value until they restart. They should get the audit event across processes and reload.
        tracing::info!(version = version.value(), by = %user.id(), "Runtime config changed");
        Ok(version.value())
    }
}

/// The runtime config as saved, with its version.
struct Saved<T> {
    value: T,
    version: Version,
}
