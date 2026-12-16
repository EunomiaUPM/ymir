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

//! The agent's editable config sections, each kept as the system parameter `/config/<section>`
//! and served under `{api}/keystore/live` (root only). Each write is audited like any parameter.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ymir_core::config::editable::{EditableTrait, InvalidSectionErrors};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::Live;
use ymir_core::types::access::{RoleTrait, SYSTEM_USER_ID, UserInfo};

use crate::entities::{EditParameterCommand, Entry, Key, NewParameterCommand, Version};
use crate::services::parameters::ParameterStoreTrait;
use crate::system::system_user;

/// Name of the EU trusted lists section (`ymir_trust::TrustListConfig`).
pub const TRUST_LIST_SECTION: &str = "trust_list";

/// Key of a section among the system parameters.
pub fn section_key(section: &str) -> Outcome<Key> {
    Key::new(format!("/config/{section}"))
}

/// What `GET` answers: the value in use and, once saved, its version.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SectionView {
    pub value: Value,
    /// `None` while it is still the one from the config file.
    pub version: Option<u64>,
}

/// What `PUT` takes: the whole section and the version it replaces (`None` the first time).
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SectionEdit {
    pub value: Value,
    #[serde(default)]
    pub expected_version: Option<u64>,
}

/// The editable sections, by name; the only writer of their [`Live`] values.
#[derive(Clone)]
pub struct ConfigSections {
    params: Arc<dyn ParameterStoreTrait>,
    sections: BTreeMap<String, Arc<dyn SectionTrait>>,
}

impl ConfigSections {
    pub fn new(params: Arc<dyn ParameterStoreTrait>) -> Self {
        Self {
            params,
            sections: BTreeMap::new(),
        }
    }

    /// Adds `live` as the section `name` (a key segment: letters, digits, `_`, `-`, `.`).
    pub fn with<T>(mut self, name: &str, live: Live<T>) -> Self
    where
        T: EditableTrait + Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        self.sections.insert(
            name.to_string(),
            Arc::new(Section {
                name: name.to_string(),
                live,
            }),
        );
        self
    }

    /// At boot, over the values of the config file: each one must validate. Then each section
    /// takes its saved value; with `overwrite` the file's are saved instead (`--overwrite-config`).
    pub async fn load_saved(&self, overwrite: bool) -> Outcome<()> {
        for (name, section) in &self.sections {
            section.check()?;
            let key = section_key(name)?;
            if overwrite {
                let description = format!("Config section {name}");
                self.params
                    .upsert(
                        &system_user(),
                        &key,
                        section.current()?,
                        &description,
                        SYSTEM_USER_ID,
                    )
                    .await?;
                tracing::info!(section = %name, "Config section saved from the config file");
                continue;
            }
            let Some(saved) = self.saved(&key).await? else {
                continue;
            };
            let from_file = section.current()?;
            match section.put(saved.value.clone()) {
                Ok(()) if saved.value != from_file => tracing::warn!(
                    section = %name,
                    "The config file differs from the saved section; using the saved one (--overwrite-config takes the file's)"
                ),
                Ok(()) => {}
                Err(e) => {
                    tracing::warn!(section = %name, error = %e, "Saved section not valid; using the config file")
                }
            }
        }
        Ok(())
    }

    /// Names of the sections.
    pub fn names(&self, user: &UserInfo) -> Outcome<Vec<String>> {
        user.require_root()?;
        Ok(self.sections.keys().cloned().collect())
    }

    pub async fn view(&self, user: &UserInfo, name: &str) -> Outcome<SectionView> {
        user.require_root()?;
        let section = self.section(name)?;
        let version = self
            .saved(&section_key(name)?)
            .await?
            .map(|saved| saved.metadata.version.value());
        Ok(SectionView {
            value: section.current()?,
            version,
        })
    }

    /// Validates, puts the new value in use and saves it; answers its version. In use first, so
    /// whoever reacts to the save's audit event reads the new value; back to the old one when the
    /// save fails (a stale `expected_version` among them).
    pub async fn edit(&self, user: &UserInfo, name: &str, edit: SectionEdit) -> Outcome<u64> {
        user.require_root()?;
        let section = self.section(name)?;
        let key = section_key(name)?;
        let previous = section.current()?;
        section.put(edit.value.clone())?;
        let description = Some(format!("Config section {name}"));
        let saved = match edit.expected_version {
            None => {
                let cmd = NewParameterCommand {
                    key,
                    value: edit.value,
                    description,
                };
                self.params
                    .create(&system_user(), &cmd)
                    .await
                    .map(|entry| entry.metadata.version)
            }
            Some(expected) => {
                let cmd = EditParameterCommand {
                    value: edit.value,
                    expected_version: Version::new(expected),
                    description,
                };
                self.params
                    .update(&system_user(), &key, &cmd, user.id())
                    .await
            }
        };
        let version = match saved {
            Ok(version) => version,
            Err(e) => {
                section.put(previous)?;
                return Err(e);
            }
        };
        // TODO (phase 6): only this process changes; with several processes the others keep the old
        // value until they restart. They should get the audit event across processes and reload.
        tracing::info!(section = %name, version = version.value(), by = %user.id(), "Config section changed");
        Ok(version.value())
    }

    fn section(&self, name: &str) -> Outcome<&Arc<dyn SectionTrait>> {
        self.sections.get(name).ok_or_else(|| {
            Errors::missing_resource(name, format!("No editable config section '{name}'"))
        })
    }

    async fn saved(&self, key: &Key) -> Outcome<Option<Entry<Value>>> {
        let found = self
            .params
            .batch(&system_user(), std::slice::from_ref(key))
            .await?;
        Ok(found.into_iter().next())
    }
}

/// A section seen as JSON, whatever its type.
trait SectionTrait: Send + Sync {
    fn current(&self) -> Outcome<Value>;
    /// Reads `value`, validates it and puts it in use.
    fn put(&self, value: Value) -> Outcome<()>;
    /// Validates the value in use.
    fn check(&self) -> Outcome<()>;
}

struct Section<T> {
    name: String,
    live: Live<T>,
}

impl<T: EditableTrait> Section<T> {
    /// The section's rules, as an [`InvalidSectionError`](ymir_core::config::editable::InvalidSectionError) naming it.
    fn validate(&self, value: &T) -> Outcome<()> {
        value
            .validate()
            .map_err(|e| Errors::invalid_section(format!("{}: {}", self.name, e.reason())))
    }
}

impl<T> SectionTrait for Section<T>
where
    T: EditableTrait + Serialize + DeserializeOwned + Send + Sync + 'static,
{
    fn current(&self) -> Outcome<Value> {
        Ok(serde_json::to_value(&*self.live.get())?)
    }

    fn put(&self, value: Value) -> Outcome<()> {
        let value: T = serde_json::from_value(value).map_err(|e| {
            Errors::format(BadFormat::Received, format!("{}: {e}", self.name)).with_source(e)
        })?;
        self.validate(&value)?;
        self.live.set(value);
        Ok(())
    }

    fn check(&self) -> Outcome<()> {
        self.validate(&self.live.get())
    }
}
