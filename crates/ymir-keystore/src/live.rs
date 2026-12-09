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

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ymir_config::live::Live;
use ymir_core::errors::{AppResult, BadFormat, Errors, Outcome};
use ymir_core::types::oauth::{RoleTrait, SYSTEM_USER_ID, UserInfo};

use crate::entities::commands::{EditParameterCommand, NewParameterCommand};
use crate::entities::key::Key;
use crate::entities::version::Version;
use crate::services::parameters::ParameterStore;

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
    params: Arc<dyn ParameterStore<Value>>,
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
        params: Arc<dyn ParameterStore<Value>>,
        validate: fn(&T) -> Outcome<()>,
    ) -> Self {
        Self {
            live,
            params,
            validate,
        }
    }

    /// At boot: the saved value when there is one that reads and validates, else `fallback`.
    pub async fn saved_or(
        params: &dyn ParameterStore<Value>,
        validate: fn(&T) -> Outcome<()>,
        fallback: T,
    ) -> T {
        match Self::saved(params).await {
            Ok(Some((value, _))) => match validate(&value) {
                Ok(()) => value,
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

    async fn saved(params: &dyn ParameterStore<Value>) -> Outcome<Option<(T, Version)>> {
        let key = Key::new(LIVE_KEY)?;
        let found = params.batch(&system(), &[key]).await?;
        let Some(entry) = found.into_iter().next() else {
            return Ok(None);
        };
        let value = serde_json::from_value(entry.value).map_err(|e| {
            Errors::format(
                BadFormat::Received,
                "Saved runtime config does not read",
                Some(Box::new(e)),
            )
        })?;
        Ok(Some((value, entry.metadata.version)))
    }

    pub async fn view(&self, user: &UserInfo) -> Outcome<LiveConfigView<T>> {
        user.require_root()?;
        let version = Self::saved(&*self.params).await?.map(|(_, v)| v.value());
        Ok(LiveConfigView {
            value: (*self.live.load()).clone(),
            version,
        })
    }

    /// Validates, saves and puts the new value in use; answers its version.
    pub async fn edit(&self, user: &UserInfo, edit: LiveConfigEdit<T>) -> Outcome<u64> {
        user.require_root()?;
        (self.validate)(&edit.value)?;
        // Checked here so a stale edit reads as HTTP 409 Conflict.
        let saved = Self::saved(&*self.params).await?.map(|(_, v)| v.value());
        if saved != edit.expected_version {
            return Err(Errors::conflict(
                format!(
                    "The runtime config changed meanwhile (saved version {saved:?}, expected {:?}); reload it",
                    edit.expected_version
                ),
                None,
            ));
        }
        let key = Key::new(LIVE_KEY)?;
        let value = serde_json::to_value(&edit.value)?;
        let version = match edit.expected_version {
            None => {
                let cmd = NewParameterCommand {
                    key,
                    value,
                    description: Some("Runtime config".into()),
                };
                self.params.create(&system(), &cmd).await?.metadata.version
            }
            Some(expected) => {
                let cmd = EditParameterCommand {
                    value,
                    expected_version: Version::new(expected),
                    description: Some("Runtime config".into()),
                };
                self.params.update(&system(), &key, &cmd, user.id()).await?
            }
        };
        // TODO (phase 6): only this process changes; with several processes the others keep the old
        // value until they restart. They should get the audit event across processes and reload.
        self.live.store(edit.value);
        tracing::info!(version = version.value(), by = %user.id(), "Runtime config changed");
        Ok(version.value())
    }

    pub fn router(self) -> Router {
        Router::new()
            .route("/", get(Self::get_live).put(Self::put_live))
            .with_state(self)
    }

    async fn get_live(
        State(state): State<LiveConfig<T>>,
        user: UserInfo,
    ) -> AppResult<Json<LiveConfigView<T>>> {
        Ok(Json(state.view(&user).await?))
    }

    async fn put_live(
        State(state): State<LiveConfig<T>>,
        user: UserInfo,
        Json(edit): Json<LiveConfigEdit<T>>,
    ) -> AppResult<Json<LiveConfigView<T>>> {
        let version = state.edit(&user, edit).await?;
        Ok(Json(LiveConfigView {
            value: (*state.live.load()).clone(),
            version: Some(version),
        }))
    }
}

/// The agent itself, owner of the system parameters.
fn system() -> UserInfo {
    ymir_oauth::acting_as(SYSTEM_USER_ID)
}
