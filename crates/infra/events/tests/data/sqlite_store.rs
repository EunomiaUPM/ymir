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

//! End-to-end SeaORM tests against SQLite in-memory:
//! migrations, v2 event filters, per-reader `event_read_states`, webhook formats, the Kafka outbox,
//! and events stored in a unit of work.

use crate::support::payloads::{
    DataAccessPayload, GrantAction, GrantDirection, IdentityGrantPayload,
};
use std::sync::Arc;

use chrono::{Duration, Utc};
use sea_orm::{Database, DatabaseConnection};
use sea_orm_migration::{MigrationTrait, MigratorTrait};
use tokio::sync::Notify;
use ymir_core::types::access::Visibility;
use ymir_data::paginated_spec::{Page, Sort};
use ymir_data::repo::sea_orm::{
    SeaOrmUnitOfWorkFactory, UnitOfWork, UnitOfWorkFactoryTrait, connect_pool,
};
use ymir_events::data::DataFactoryTrait;
use ymir_events::data::migrations::get_events_migrations;
use ymir_events::data::repo::sea_orm::SeaOrmDataFactory;
use ymir_events::entities::CreateSubscriptionDto;
use ymir_events::entities::EventFilter;
use ymir_events::entities::WebhookDeliveryFormat;
use ymir_events::entities::{DeliveryStatus, OutboxRecord, OutboxStatus};
use ymir_events::{
    EventBus, EventContext, EventDispatcher, EventPayloadTrait, EventSinkTrait, EventSource,
    PendingEventsWorker, RetryPolicy, RetryWorker, TypedEventSink,
};
use ymir_oauth::{Owner, OwnerScope};

struct TestMigrator;

impl MigratorTrait for TestMigrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        get_events_migrations()
    }
}

async fn setup_db() -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    TestMigrator::up(&db, None).await.unwrap();
    db
}

fn shared_owner() -> Owner {
    Owner::new(
        "user-alice",
        "/admin/upm".parse().unwrap(),
        Visibility::Public,
    )
}

#[tokio::test]
async fn per_reader_read_state_is_isolated_between_users_on_immutable_events() {
    let db = setup_db().await;
    let factory = SeaOrmDataFactory::new(db);
    let event_repo = factory.event_repository();

    let ctx = EventContext::for_owner(shared_owner())
        .with_transfer_id("tr-101")
        .with_agreement_id("ag-101");
    let source = EventSource {
        dataspace_id: Some("ds-test".to_string()),
        participant_id: Some("did:web:alice".to_string()),
        service: "dataplane".to_string(),
        instance_id: "dp-1".to_string(),
        crate_name: "dataplane".to_string(),
    };

    let access = DataAccessPayload {
        allowed: true,
        transfer_id: "tr-101".to_string(),
        agreement_id: Some("ag-101".to_string()),
        dataset_id: Some("asset-1".to_string()),
        channel: "http_proxy".to_string(),
        method: Some("GET".to_string()),
        path: Some("/".to_string()),
        status_code: Some(200),
        bytes_transferred: Some(64),
        duration_ms: None,
        peer_id: None,
        denial_reason: None,
    }
    .to_envelope(&ctx, source.clone())
    .unwrap();
    let grant_ctx = EventContext::for_owner(shared_owner());
    let denied = IdentityGrantPayload {
        action: GrantAction::Rejected,
        grant_id: "grant-1".to_string(),
        direction: GrantDirection::Received,
        kind: "consumer".to_string(),
        status: "Rejected".to_string(),
        previous_status: None,
        peer_participant_id: None,
        peer_participant_nick: None,
        vc_types: vec![],
        token_fingerprint: None,
        expires_at: None,
        reason: Some("revoked".to_string()),
    }
    .to_envelope(&grant_ctx, source)
    .unwrap();

    event_repo.insert_event(&access).await.unwrap();
    event_repo.insert_event(&denied).await.unwrap();

    let all = OwnerScope::All;
    let alice = Some("user-alice".to_string());
    let bob = Some("user-bob".to_string());

    assert_eq!(
        event_repo.count_unread(&all, alice.clone()).await.unwrap(),
        2
    );
    assert_eq!(event_repo.count_unread(&all, bob.clone()).await.unwrap(), 2);

    // Alice marks one event read; Bob's unread count must remain untouched.
    let updated = event_repo
        .mark_read(&all, alice.clone(), Some(access.id.clone()))
        .await
        .unwrap();
    assert_eq!(updated, 1);

    // Repeating mark_read for Alice is idempotent (inserts 0 additional read rows).
    let repeated = event_repo
        .mark_read(&all, alice.clone(), Some(access.id.clone()))
        .await
        .unwrap();
    assert_eq!(repeated, 0);

    assert_eq!(
        event_repo.count_unread(&all, alice.clone()).await.unwrap(),
        1
    );
    assert_eq!(event_repo.count_unread(&all, bob.clone()).await.unwrap(), 2);

    let fetched_alice = event_repo
        .get_event_by_id(&all, &access.id, alice.clone())
        .await
        .unwrap()
        .unwrap();
    assert!(fetched_alice.read_at.is_some());

    let fetched_bob = event_repo
        .get_event_by_id(&all, &access.id, bob.clone())
        .await
        .unwrap()
        .unwrap();
    assert!(fetched_bob.read_at.is_none());

    // Filtering by read status and canonical metadata returns accurate slices.
    let unread_for_alice = EventFilter {
        read: Some(false),
        ..Default::default()
    };
    let (items, total) = event_repo
        .list_events(
            &all,
            &unread_for_alice,
            alice.clone(),
            &Page::default(),
            &Sort::CreatedAtDesc,
        )
        .await
        .unwrap();
    assert_eq!(total, 1);
    assert_eq!(items[0].envelope.id, denied.id);

    let by_transfer = EventFilter {
        transfer_id: Some("tr-101".to_string()),
        participant_id: Some("did:web:alice".to_string()),
        ..Default::default()
    };
    let (items, total) = event_repo
        .list_events(
            &all,
            &by_transfer,
            bob.clone(),
            &Page::default(),
            &Sort::CreatedAtDesc,
        )
        .await
        .unwrap();
    assert_eq!(total, 1);
    assert_eq!(items[0].envelope.id, access.id);
    assert_eq!(
        items[0].envelope.source.dataspace_id.as_deref(),
        Some("ds-test")
    );
}

#[tokio::test]
async fn subscription_persists_delivery_format_and_topic_pattern() {
    let db = setup_db().await;
    let factory = SeaOrmDataFactory::new(db);
    let sub_repo = factory.subscription_repository();

    let created = sub_repo
        .create_subscription(
            shared_owner(),
            CreateSubscriptionDto {
                visibility: Some(Visibility::Public),
                callback_address: "https://hook.example/events".to_string(),
                topic_pattern: "transfer.*".to_string(),
                secret: None,
                headers: None,
                retry_limit: Some(4),
                delivery_format: Some(WebhookDeliveryFormat::PayloadOnly),
                expiration_time: None,
            },
        )
        .await
        .unwrap();

    assert_eq!(created.delivery_format, WebhookDeliveryFormat::PayloadOnly);

    let matched = sub_repo
        .get_matching_subscriptions(&shared_owner(), &"transfer.started".parse().unwrap())
        .await
        .unwrap();
    assert_eq!(matched.len(), 1);
    assert_eq!(
        matched[0].delivery_format,
        WebhookDeliveryFormat::PayloadOnly
    );
}

#[tokio::test]
async fn outbox_repository_handles_enqueue_reschedule_delivery_and_dlq() {
    let db = setup_db().await;
    let factory = SeaOrmDataFactory::new(db);
    let outbox = factory.outbox_repository();

    let now = Utc::now();
    let rec1 = OutboxRecord {
        id: "ob-1".to_string(),
        sink_name: "kafka".to_string(),
        event_id: "urn:uuid:11111111-1111-1111-1111-111111111111".to_string(),
        destination: "dataspace.events".to_string(),
        partition_key: "ag-1".to_string(),
        envelope_json: serde_json::json!({ "ok": true }),
        attempts: 1,
        next_retry_at: now - Duration::seconds(5),
        last_error: Some("timeout".to_string()),
        status: OutboxStatus::Pending,
        created_at: now,
        delivered_at: None,
    };
    let rec2 = OutboxRecord {
        id: "ob-2".to_string(),
        next_retry_at: now + Duration::seconds(60),
        ..rec1.clone()
    };

    outbox.enqueue(&rec1).await.unwrap();
    outbox.enqueue(&rec2).await.unwrap();

    let due = outbox.get_due_pending(now, 10).await.unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].id, "ob-1");

    outbox.mark_delivered("ob-1", 2).await.unwrap();
    outbox
        .reschedule("ob-2", 2, now - Duration::seconds(1), "broker down")
        .await
        .unwrap();

    let due_after = outbox.get_due_pending(now, 10).await.unwrap();
    assert_eq!(due_after.len(), 1);
    assert_eq!(due_after[0].id, "ob-2");
    assert_eq!(due_after[0].attempts, 2);

    outbox
        .mark_dead_letter("ob-2", 3, "permanent")
        .await
        .unwrap();
    assert!(outbox.get_due_pending(now, 10).await.unwrap().is_empty());
}

#[tokio::test]
async fn events_stored_in_a_unit_of_work_wait_for_its_commit_and_are_dispatched_once() {
    let db = setup_db().await;
    let factory: Arc<dyn DataFactoryTrait> = Arc::new(SeaOrmDataFactory::new(db.clone()));
    let units: Arc<dyn UnitOfWorkFactoryTrait> = Arc::new(SeaOrmUnitOfWorkFactory::new(db.clone()));

    factory
        .subscription_repository()
        .create_subscription(
            shared_owner(),
            CreateSubscriptionDto {
                visibility: Some(Visibility::Public),
                callback_address: "http://127.0.0.1:1/unreachable-hook".to_string(),
                topic_pattern: "dataplane:**".to_string(),
                secret: None,
                headers: None,
                retry_limit: Some(3),
                delivery_format: Some(WebhookDeliveryFormat::Envelope),
                expiration_time: None,
            },
        )
        .await
        .unwrap();

    let pending_wake = Arc::new(Notify::new());
    let retry_wake = Arc::new(Notify::new());
    let policy = RetryPolicy {
        max_attempts: 3,
        initial_backoff_secs: 1,
        timeout_secs: 1,
        poll_interval_secs: 1,
        ..RetryPolicy::default()
    };
    let bus = Arc::new(
        EventBus::new(
            factory.event_repository(),
            factory.subscription_repository(),
            factory.delivery_repository(),
            factory.dlq_repository(),
            policy.clone(),
            64,
        )
        .with_outbox(factory.clone(), pending_wake.clone()),
    );
    let mut listener = bus.subscribe();
    let worker = PendingEventsWorker::new(
        factory.clone(),
        units,
        bus.broadcast_sender(),
        pending_wake.clone(),
        retry_wake,
    );

    let ctx = EventContext::for_owner(shared_owner()).with_transfer_id("tr-uow");
    let payload = DataAccessPayload {
        allowed: true,
        transfer_id: "tr-uow".to_string(),
        agreement_id: Some("ag-uow".to_string()),
        dataset_id: None,
        channel: "http_proxy".to_string(),
        method: Some("GET".to_string()),
        path: Some("/".to_string()),
        status_code: Some(200),
        bytes_transferred: Some(42),
        duration_ms: None,
        peer_id: None,
        denial_reason: None,
    };

    // A rollback drops the stored event and the wake-up.
    let uow = UnitOfWork::begin(&db).await.unwrap();
    {
        let sink = bus.within(&uow).expect("transactional sink");
        sink.emit(&ctx, &payload).await.unwrap();
    }
    uow.rollback().await.unwrap();
    assert_eq!(worker.process_batch().await.unwrap(), 0);
    assert!(listener.try_recv().is_err());

    // A commit keeps it pending and wakes the worker, which dispatches it once.
    let woken = pending_wake.notified();
    tokio::pin!(woken);
    woken.as_mut().enable();
    let uow = UnitOfWork::begin(&db).await.unwrap();
    {
        let sink = bus.within(&uow).expect("transactional sink");
        sink.emit(&ctx, &payload).await.unwrap();
    }
    uow.commit().await.unwrap();
    tokio::time::timeout(std::time::Duration::from_millis(200), woken)
        .await
        .expect("worker woken on commit");

    assert_eq!(worker.process_batch().await.unwrap(), 1);
    assert_eq!(worker.process_batch().await.unwrap(), 0);
    let heard = listener
        .try_recv()
        .expect("event broadcast after the commit");
    assert_eq!(
        heard.correlation.flow_refs.transfer_id.as_deref(),
        Some("tr-uow")
    );

    // Its delivery is pending and due now, so the retry worker attempts it.
    let deliveries = factory
        .delivery_repository()
        .list_by_event(&OwnerScope::All, heard.id.as_str())
        .await
        .unwrap();
    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].status, DeliveryStatus::Pending);

    let retry_worker = RetryWorker::new(
        factory.event_repository(),
        factory.subscription_repository(),
        factory.delivery_repository(),
        factory.dlq_repository(),
        Arc::new(EventDispatcher::new(std::time::Duration::from_millis(250))),
        policy,
    );
    assert_eq!(retry_worker.process_batch().await.unwrap(), 1);
}

/// In a file, as an agent has it: while some write, the worker that dispatches waits for its turn
/// instead of failing with "database is locked".
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn events_are_dispatched_while_others_are_written() {
    const WRITERS: usize = 4;
    const EVENTS: usize = 25;

    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("concurrent_events.db");
    let _ = std::fs::remove_file(&file);
    let url = format!("sqlite://{}?mode=rwc", file.display());
    // The pool of the agents: `Database::connect` alone gives SQLite a single connection.
    let db = connect_pool(url).await.unwrap();
    TestMigrator::up(&db, None).await.unwrap();

    let factory: Arc<dyn DataFactoryTrait> = Arc::new(SeaOrmDataFactory::new(db.clone()));
    let units: Arc<dyn UnitOfWorkFactoryTrait> = Arc::new(SeaOrmUnitOfWorkFactory::new(db.clone()));
    let wake = Arc::new(Notify::new());
    let bus = Arc::new(
        EventBus::new(
            factory.event_repository(),
            factory.subscription_repository(),
            factory.delivery_repository(),
            factory.dlq_repository(),
            RetryPolicy::default(),
            WRITERS * EVENTS,
        )
        .with_outbox(factory.clone(), wake.clone()),
    );
    let worker = PendingEventsWorker::new(
        factory,
        units,
        bus.broadcast_sender(),
        wake,
        Arc::new(Notify::new()),
    );

    let mut writers = tokio::task::JoinSet::new();
    for writer in 0..WRITERS {
        let (bus, db) = (bus.clone(), db.clone());
        writers.spawn(async move {
            for n in 0..EVENTS {
                let uow = UnitOfWork::begin(&db).await.unwrap();
                let transfer = format!("tr-{writer}-{n}");
                let ctx = EventContext::for_owner(shared_owner()).with_transfer_id(&transfer);
                let sink = bus.within(&uow).expect("transactional sink");
                sink.emit(&ctx, &access_to(&transfer)).await.unwrap();
                drop(sink);
                uow.commit().await.unwrap();
            }
        });
    }

    let mut dispatched = 0;
    while !writers.is_empty() {
        dispatched += worker.process_batch().await.unwrap();
        while let Some(written) = writers.try_join_next() {
            written.unwrap();
        }
    }
    loop {
        match worker.process_batch().await.unwrap() {
            0 => break,
            more => dispatched += more,
        }
    }
    assert_eq!(dispatched, WRITERS * EVENTS);
}

fn access_to(transfer: &str) -> DataAccessPayload {
    DataAccessPayload {
        allowed: true,
        transfer_id: transfer.to_string(),
        agreement_id: None,
        dataset_id: None,
        channel: "http_proxy".to_string(),
        method: None,
        path: None,
        status_code: Some(200),
        bytes_transferred: None,
        duration_ms: None,
        peer_id: None,
        denial_reason: None,
    }
}
