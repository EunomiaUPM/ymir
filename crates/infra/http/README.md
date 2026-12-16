# ymir-http

HTTP plumbing shared by the ymir servers: the health and OpenAPI routers, request extractors, the
404 fallback, server tracing and telemetry, and, with `grpc`, the helpers every gRPC adapter repeats.

**Depends on:** ymir-core, ymir-client, ymir-data (`grpc` only) · **Used by:** ymir-boot, -events,
-module-loader, -verifier, -wallet-client; heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `grpc` | `grpc`: `Errors` → `Status`, proto field parsing, JSON ↔ `google.protobuf.Struct`, list pages | no |

## Contents

| Module | What it holds |
|---|---|
| `routers` | `HealthRouter`, `OpenapiRouter` (with its public paths `JSON` and `SWAGGER`), the `not_found` fallback and `with_security_headers` (`nosniff`, `x-frame-options`, `referrer-policy` on every response) |
| `extract` | `Extract` (bodies, query parameters, `GNAP`/`Bearer` tokens, path URNs) and the axum extractors `PathId` (base64url ids in paths) and `ExtractedHeaders` |
| `telemetry` | `Telemetry` (logs and OTLP), `HttpTracing` (server spans, request id, duration histograms) and `TraceParent` |
| `routes` | `fill` and `base` for route templates; each crate keeps its own paths |
| `grpc` | `IntoStatus`, `ProtoField`, `JsonStruct`, `ListParams`/`PageMeta` |

**Entry points:** the boot calls `Telemetry::init` first, wraps the composed router with
`HttpTracing::wrap` (request id, span, duration, in that order), sets `not_found` as its fallback
and mounts `HealthRouter` and `OpenapiRouter`; gRPC servers take `HttpTracing::grpc_layer`.
Handlers call `Extract::payload(input)?`, `Extract::bearer_token(&headers)?`…

The request id is the caller's `x-request-id` when it is 1 to 64 characters of `A-Z a-z 0-9 - _`,
or a new UUID otherwise; the span, the handler and the response all carry it.

## HTTP API

`GET /health`, `/healthz`, `/liveness`, `/readiness` and `/health/circuits`; `GET /openapi.json`
and the Swagger UI page at `GET /openapi` (swagger-ui-dist pinned, with Subresource Integrity).

## Tests

`cargo test -p ymir-http --all-features` — no services needed.
