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

//! Store implementation over the repository.

use std::sync::Arc;

use ymir_events::ResourceAction;

use crate::entities::KeystoreAuditPayload;
use ymir_events::{EventContext, EventSinkTrait, NoopEventSink, TypedEventSink};
use ymir_core::errors::{Errors, Outcome};
use ymir_data::query::QueryFilter;
use ymir_core::types::access::{UserInfo, Visibility};

use crate::data::repo::traits::ParameterRepoTrait;
use crate::entities::{EditParameterCommand, NewParameterCommand};
use crate::entities::Entry;
use crate::entities::PrefixFilter;
use crate::entities::Key;
use crate::entities::Version;
use crate::errors::{EntryKind, KeystoreErrors};
use crate::services::parameters::ParameterStoreTrait;

/// Parameter store over a repository, emitting redacted `KeystoreAuditPayload` events.
pub struct ParameterStore {
    repo: Arc<dyn ParameterRepoTrait>,
    events: Arc<dyn EventSinkTrait>,
}

impl ParameterStore {
    pub fn new(repo: Arc<dyn ParameterRepoTrait>) -> Self {
        Self {
            repo,
            events: Arc::new(NoopEventSink),
        }
    }

    /// Publishes create, update and delete audit events on `events`.
    pub fn with_event_sink(mut self, events: Arc<dyn EventSinkTrait>) -> Self {
        self.events = events;
        self
    }

    async fn emit_audit(&self, user: &UserInfo, action: ResourceAction, key: &Key) {
        let ctx = EventContext::for_user_with_visibility(user, Visibility::Private);
        let payload = KeystoreAuditPayload {
            action,
            entry_kind: "parameter".to_string(),
            entry_id: key.as_str().to_string(),
            name: key.as_str().to_string(),
            key_type: None,
            value_redacted: true,
        };
        if let Err(err) = TypedEventSink::emit(&*self.events, &ctx, &payload).await {
            tracing::warn!(error = %err, key = %key, "Failed to emit keystore parameter audit event");
        }
    }
}

#[async_trait::async_trait]
impl ParameterStoreTrait for ParameterStore {
    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn create(
        &self,
        user: &UserInfo,
        cmd: &NewParameterCommand<serde_json::Value>,
    ) -> Outcome<Entry<serde_json::Value>> {
        let entry = self.repo.create_parameter(user.id(), cmd).await?;
        self.emit_audit(user, ResourceAction::Created, &entry.metadata.key)
            .await;
        Ok(entry)
    }

    #[tracing::instrument(
        level = "info",
        skip_all,
        err,
        fields(user = %user.id(), key = %key)
    )]
    async fn read(&self, user: &UserInfo, key: &Key) -> Outcome<Entry<serde_json::Value>> {
        self.repo
            .get_parameter_by_key(user.id(), key)
            .await?
            .ok_or_else(|| Errors::entry_not_found(EntryKind::Parameter, key))
    }

    #[tracing::instrument(
        level = "info",
        skip_all,
        err,
        fields(user = %user.id(), key = %key)
    )]
    async fn update(
        &self,
        user: &UserInfo,
        key: &Key,
        cmd: &EditParameterCommand<serde_json::Value>,
        actor: &str,
    ) -> Outcome<Version> {
        let entry = self
            .repo
            .put_parameter(user.id(), key, cmd, actor)
            .await?;
        self.emit_audit(user, ResourceAction::Updated, &entry.metadata.key)
            .await;
        Ok(entry.metadata.version)
    }

    #[tracing::instrument(
        level = "info",
        skip_all,
        err,
        fields(user = %user.id(), key = %key)
    )]
    async fn delete(&self, user: &UserInfo, key: &Key) -> Outcome<()> {
        self.repo
            .delete_parameter(user.id(), key)
            .await?;
        self.emit_audit(user, ResourceAction::Deleted, key).await;
        Ok(())
    }

    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn list(
        &self,
        user: &UserInfo,
        filter: &PrefixFilter,
    ) -> Outcome<Vec<Entry<serde_json::Value>>> {
        filter.validate()?;
        let mut filter = filter.clone();
        filter.user_id = crate::services::owner_for_list(user, filter.user_id.as_deref())?;
        self.repo.get_all_parameters(&filter).await
    }

    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn batch(
        &self,
        user: &UserInfo,
        keys: &[Key],
    ) -> Outcome<Vec<Entry<serde_json::Value>>> {
        if keys.is_empty() {
            return Ok(vec![]);
        }
        self.repo
            .get_batch_parameters(user.id(), keys)
            .await
    }
}
