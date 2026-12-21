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

//! `KeystoreListener`: reacts to `created` and `updated` writes of its key, ignores other keys and
//! topics, survives a failed reaction and stops on cancellation.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::json;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use ymir_core::errors::Errors;
use ymir_events::data::repo::traits::{
    MockEventDeadLetterRepoTrait, MockEventDeliveryRepoTrait, MockEventStoreRepoTrait,
    MockEventSubscriptionRepoTrait,
};
use ymir_events::{EventBus, EventEnvelope, RetryPolicy};
use ymir_keystore::{IDENTITY_KEY, KeystoreListener};
use ymir_module_loader::BackgroundWorker;

use crate::support::scopes::TestUsers;

fn keystore_envelope(topic: &str, key_name: &str) -> EventEnvelope {
    EventEnvelope::new(
        TestUsers::owner("system"),
        topic.parse().expect("valid Topic"),
        "ymir-keystore",
        1,
        None,
        json!({ "name": key_name }),
    )
}

#[tokio::test]
async fn keystore_listener_reacts_only_to_matching_parameter_writes_and_survives_errors() {
    let bus = EventBus::new(
        Arc::new(MockEventStoreRepoTrait::new()),
        Arc::new(MockEventSubscriptionRepoTrait::new()),
        Arc::new(MockEventDeliveryRepoTrait::new()),
        Arc::new(MockEventDeadLetterRepoTrait::new()),
        RetryPolicy::default(),
        32,
    );
    let tx = bus.broadcast_sender();
    let hits = Arc::new(AtomicUsize::new(0));
    let done = Arc::new(Notify::new());

    let hits_cl = hits.clone();
    let done_cl = done.clone();
    let listener = KeystoreListener::new("identity-rebind", bus.clone(), IDENTITY_KEY, move || {
        let hits = hits_cl.clone();
        let done = done_cl.clone();
        async move {
            let n = hits.fetch_add(1, Ordering::SeqCst) + 1;
            if n == 1 {
                return Err(Errors::crazy("transient wallet failure"));
            }
            done.notify_waiters();
            Ok(())
        }
    });

    let cancel = CancellationToken::new();
    let child = cancel.child_token();
    let handle = tokio::spawn(async move { Box::new(listener).run(child).await });
    // Yield once so the listener subscribes to the broadcast channel before publishing.
    tokio::task::yield_now().await;

    // Unrelated key and deleted topic must be ignored.
    let _ = tx.send(keystore_envelope(
        "keystore_parameters:updated",
        "/other/key",
    ));
    let _ = tx.send(keystore_envelope(
        "keystore_parameters:deleted",
        IDENTITY_KEY,
    ));

    // Matching `created` (fails transiently -> worker stays alive) followed by `updated` (succeeds).
    let _ = tx.send(keystore_envelope(
        "keystore_parameters:created",
        IDENTITY_KEY,
    ));
    let _ = tx.send(keystore_envelope(
        "keystore_parameters:updated",
        IDENTITY_KEY,
    ));

    tokio::time::timeout(Duration::from_secs(2), done.notified())
        .await
        .expect("KeystoreListener reacted to both matching parameter writes");
    assert_eq!(hits.load(Ordering::SeqCst), 2);

    cancel.cancel();
    handle.await.unwrap().unwrap();
}
