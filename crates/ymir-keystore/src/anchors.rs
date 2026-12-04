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

//! The trust anchors as the system parameter [`ANCHORS_KEY`] (a list of `{pem, provider,
//! country}`): loaded into a [`LiveAnchors`] at boot and again on each write.

use std::sync::Arc;

use serde_json::Value;
use ymir_core::errors::Outcome;
use ymir_core::types::oauth::SYSTEM_USER_ID;
use ymir_events::EventBus;
use ymir_trust::{LiveAnchors, TrustAnchor};

use crate::entities::key::Key;
use crate::listener::KeystoreListener;
use crate::services::parameters::ParameterStore;

/// Key of the trust anchors among the system parameters.
pub const ANCHORS_KEY: &str = "/trust/anchors";

/// Reads the parameter into `anchors` (none without it) and says how many there are.
pub async fn load_anchors(params: &dyn ParameterStore<Value>, anchors: &LiveAnchors) -> Outcome<usize> {
    let found = params.batch(&ymir_oauth::acting_as(SYSTEM_USER_ID), &[Key::new(ANCHORS_KEY)?]).await?;
    let list = found.into_iter().next().map(|e| TrustAnchor::from_value(&e.value)).unwrap_or_default();
    let count = list.len();
    anchors.set(list);
    tracing::info!(count, "Trust anchors loaded");
    Ok(count)
}

/// Reloads `anchors` each time the parameter is written or deleted.
pub fn anchors_listener(
    bus: EventBus,
    params: Arc<dyn ParameterStore<Value>>,
    anchors: Arc<LiveAnchors>,
) -> KeystoreListener {
    KeystoreListener::new("trust-anchors", bus, ANCHORS_KEY, move || {
        let (params, anchors) = (params.clone(), anchors.clone());
        async move { load_anchors(&*params, &anchors).await.map(|_| ()) }
    })
    .also_on_delete()
}
