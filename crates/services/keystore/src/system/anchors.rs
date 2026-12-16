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

//! The trust anchors: the system parameters [`ANCHORS_KEY`] (set by hand, a list of `{pem,
//! provider, country}`) and [`EU_LIST_KEY`] (from the EU trusted lists, see `trust_list`), both
//! loaded into a `Live<Vec<TrustAnchor>>` at boot and again on each change.

use std::sync::Arc;

use ymir_core::errors::Outcome;
use ymir_core::types::Live;
use ymir_events::EventBus;
use ymir_trust::TrustAnchor;
use ymir_trust::anchors::assemble;

use crate::entities::Key;
use crate::services::parameters::ParameterStoreTrait;
use crate::system::{KeystoreListener, system_user};

/// Key of the trust anchors set by hand among the system parameters.
pub const ANCHORS_KEY: &str = "/trust/anchors";

/// Key of the anchors taken from the EU trusted lists (`anchors` of its value).
pub const EU_LIST_KEY: &str = "/trust/eu-list";

/// Reads both parameters into `anchors` (none without them) and says how many there are.
pub async fn load_anchors(
    params: &dyn ParameterStoreTrait,
    anchors: &Live<Vec<TrustAnchor>>,
) -> Outcome<usize> {
    let keys = [Key::new(ANCHORS_KEY)?, Key::new(EU_LIST_KEY)?];
    let found = params.batch(&system_user(), &keys).await?;
    let value_of = |key: &str| {
        found
            .iter()
            .find(|e| e.metadata.key.as_str() == key)
            .map(|e| &e.value)
    };
    let list = assemble(value_of(ANCHORS_KEY), value_of(EU_LIST_KEY));
    let count = list.len();
    anchors.set(list);
    tracing::info!(count, "Trust anchors loaded");
    Ok(count)
}

/// Reload `anchors` each time either parameter is written or deleted.
pub fn anchors_listeners(
    bus: EventBus,
    params: Arc<dyn ParameterStoreTrait>,
    anchors: Live<Vec<TrustAnchor>>,
) -> Vec<KeystoreListener> {
    [
        ("trust-anchors", ANCHORS_KEY),
        ("trust-eu-list", EU_LIST_KEY),
    ]
    .into_iter()
    .map(|(name, key)| {
        let (params, anchors) = (params.clone(), anchors.clone());
        KeystoreListener::new(name, bus.clone(), key, move || {
            let (params, anchors) = (params.clone(), anchors.clone());
            async move { load_anchors(&*params, &anchors).await.map(|_| ()) }
        })
        .also_on_delete()
    })
    .collect()
}
