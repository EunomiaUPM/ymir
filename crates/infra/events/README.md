# ymir-events

Events of a dataspace agent: one envelope for every event, typed payloads, a local bus that stores
them and delivers them to webhooks, and a pipeline of sinks (local bus, OpenTelemetry logs, stdout,
a remote bus, Kafka) that every module emits to.

**Depends on:** ymir-core, -client, -http, -data, -oauth, -module-loader · **Used by:**
ymir-keystore, heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `kafka` | The Kafka sink, its outbox relay and the rdkafka producer (`KafkaEventSink`, `KafkaOutboxWorker`, `KafkaRouting`, `KafkaProducerTrait`, `RdkafkaProducerAdapter`) | no |
| `mock` | mockall doubles of the repository traits, `EventSinkTrait` and `KafkaProducerTrait` | no |
| `sea-orm` | The SeaORM repositories (`data::repo::sea_orm`), the migrations, `EventsModule`, which builds the bus on them, and events in a unit of work (`EventSinkTrait::within`, `TransactionalEventSink`, `EventBus::with_outbox`, `PendingEventsWorker`) | no |

Without `kafka`, `events.kafka.enabled: true` is a configuration error. The outbox table exists
either way. Without `sea-orm` the crate needs no database: an agent that only emits uses
`StandaloneEventsModule`.

## Contents

| Module | What it holds |
|---|---|
| `config` | `EventsConfig` (the `events` block: local store, OTLP, Kafka, stdout, remote bus), `EventsConfigTrait`, and `EventNodeIdentity`, the identity stamped on every event |
| `entities` | `EventEnvelope` and its parts (`envelope`: taxonomy, actor, source, refs, integrity), `EventPayloadTrait` and `EventContext`, `Topic` and `TopicPattern` (`*`, `**`), stored records and API bodies |
| `services::event_bus` | `EventBus` (store, broadcast, a delivery per matching subscription; with an outbox, only store), `PendingEventsWorker` (`sea-orm`: deliveries and broadcast of the stored events once committed), `EventDispatcher` (one signed webhook POST), `RetryWorker`, `RetryPolicy` |
| `services::event_sink` | `EventSinkTrait` / `TypedEventSink`, `EventPipelineBuilder`, `CompositeEventSink`, the sinks, `AsyncTelemetrySink`, `TransactionalEventSink` (`sea-orm`) |
| `data` | `repo::traits` (the repository traits), and with `sea-orm` `repo::sea_orm` (tables, repositories, `SeaOrmDataFactory`) and `migrations`; `DataFactoryTrait` |
| `http` | The API below: its paths (`EventRoutes`, `SubscriptionRoutes`, `DlqRoutes`) and routers |
| `setup` | `EventsModule` (`sea-orm`: bus with its outbox, pipeline, API, pending-events and retry workers, and migrations) and `StandaloneEventsModule` (the pipeline alone) |

**Entry points:** a module gets an `Arc<dyn EventSinkTrait>` and calls `emit(&ctx, &payload)`;
`EventsModule::compose(root, &config)` builds it in the agent that serves the bus (and
shares its `node_identity()`), and `StandaloneEventsModule::compose(&config)` in agents
without one; both check the section first, hand the sink out with `event_sink()` and are
registered as modules, so their workers run. `NoopEventSink` when
there is nothing to emit to. In-process listeners call `EventBus::subscribe`.

Every envelope goes through the pipeline: the local bus is critical (its failure fails the emit),
the others only log and count. `TelemetryStream` events are queued and flushed in the background;
`AuditDurable` ones are sent before `emit` returns. Kafka sends each event in its own task, so two
events with the same key may arrive out of order.

Inside a unit of work, `sink.within(&uow)` gives the pipeline bound to its transaction: the local
bus stores the events there as pending (`TransactionalEventSink`), the other sinks and the telemetry
queue get them only after the commit, and a rollback drops them. `None` when the bus has no outbox
or the unit of work no transaction.

## Webhook delivery

In `EventsModule` the bus has an outbox: `publish` only stores the event and wakes the
`PendingEventsWorker`, which, once the event is committed, creates its deliveries (due now), marks
it dispatched, broadcasts it and wakes the `RetryWorker`, which makes the first attempt. A bus
without an outbox makes the first attempt right after the publish. 2xx is delivered; 408, 429, 5xx or an unreachable
webhook is retried with backoff (`RetryPolicy`: 5 attempts, 5 s ×2 up to an hour, 20 % jitter);
any other status, or the last attempt, goes to the dead letter queue. `RetryWorker` takes 50 due
deliveries every `poll_interval_secs` or when woken, until a batch comes back short, including
first attempts that never recorded a result (the process stopped). A delivery whose event or subscription is gone, or whose subscription is
inactive, is closed without a dead letter. The body is the payload or the whole envelope
(`delivery_format`), signed with `X-Hub-Signature-256` when the subscription has a `secret`.

## Adding an event type

1. In the crate that emits it, a `Serialize` struct with `impl EventPayloadTrait`: `TOPIC`,
   `PAYLOAD_TYPE` (`<domain>.<name>.v1`), `CATEGORY`, `CRATE_NAME`, and `delivery_class`,
   `severity`, `subject` or `flow_refs` when the defaults do not fit.
2. Emit it with `sink.emit(&EventContext::for_user(&user), &payload)` (or `for_owner`, `for_peer`).
3. Add it to the table below, so whoever reads the bus, Kafka or the logs knows what arrives.
4. Check it with a `MockEventSinkTrait`, or `GET /api/v1/events?topic=<topic>`.

## Event types

Each payload lives in the crate that emits it. `<action>` is the payload's action field.

| Crate | Payload | Topics | `payload_type` |
|---|---|---|---|
| ymir-keystore | `KeystoreAuditPayload` | `keystore_<entry_kind>s:<action>` | `security.keystore_audit.v1` |
| ds-agent auth | `IdentityGrantPayload` | `grants:<action>` | `identity.grant.v1` |
| ds-agent auth | `VerificationPayload` | `verifications:<action>` | `identity.verification.v1` |
| ds-agent auth | `CredentialIssuancePayload` | `issuances:<action>` | `identity.credential_issuance.v1` |
| ds-agent catalog-agent | `CatalogResourcePayload` | `<resource_kind>:<action>` | `dataspace.catalog_resource.v1` |
| ds-agent catalog-agent | `PolicyDefinitionPayload` | `policies:<action>` | `dataspace.policy_definition.v1` |
| ds-agent negotiation-agent | `NegotiationTransitionPayload` | `negotiations:<transition>` | `dataspace.negotiation_transition.v1` |
| ds-agent negotiation-agent | `AgreementLifecyclePayload` | `agreements:<action>` | `dataspace.agreement_lifecycle.v1` |
| ds-agent transfer-agent | `TransferTransitionPayload` | `transfers:<transition>` | `dataspace.transfer_transition.v1` |
| ds-agent common | `ProtocolMessagePayload` | `<process_kind>_messages:<verb>` | `dataspace.protocol_message.v1` |
| ds-agent connector | `ConnectorLifecyclePayload` | `connector_<kind>s:<action>` | `dataspace.connector.v1` |
| ds-agent common | `PolicyDecisionPayload` | `usage_control:pdp:evaluated` | `usage_control.decision.v1` |
| ds-agent dataplane | `DataplaneStatePayload` | `dataplane:transfer:state_changed` | `dataplane.transfer_state.v1` |
| ds-agent dataplane | `DataAccessPayload` (telemetry) | `dataplane:data:accessed`, `dataplane:data:rejected` | `dataplane.data_access.v1` |
| ds-agent dataplane | `ObligationExecutionPayload` | `usage_control:obligation:executed` | `usage_control.obligation.v1` |

## HTTP API

Under `/api/v1/events`, behind the process's token validator; reads see what the caller's role
sees, writes act on the caller's records.

| Method | Path | |
|---|---|---|
| GET, POST | `/` | Page of stored events (`topic` pattern); publish one. Only root may set `id`, `timestamp`, `sequence`, `actor` and `source` (a relayed envelope) |
| GET | `/stream` | Server-sent events as they are published; lagging clients skip events |
| GET, POST | `/unread-count`, `/read-all`, `/{id}/read` | Read state of the caller |
| GET | `/{id}`, `/{id}/deliveries` | One event (UUID or `urn:uuid:…`) and its deliveries |
| GET, POST, PUT, DELETE | `/subscriptions`, `/subscriptions/{id}` | Webhook subscriptions |
| GET, DELETE, POST | `/dlq`, `/dlq/{id}`, `/dlq/{id}/replay`, `/dlq/replay-all` | Dead letters and their replay |

## Tests

`cargo test -p ymir-events --all-features` — no services needed (the `services` tests need `mock`,
and `sea-orm` for the pending-events ones; the `data` ones `mock` and `sea-orm`); sample payloads live in
`tests/support/payloads.rs`. The Postgres store tests are ignored; `YMIR_TEST_DATABASE_URL` and
`--ignored` run them. The Kafka sink and relay are tested with a mocked producer only, never
against a broker.
