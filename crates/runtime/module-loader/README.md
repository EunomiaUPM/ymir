# ymir-module-loader

How an agent is put together from modules: each module brings its HTTP and gRPC surfaces,
background workers and boot seeders; the composer joins them for the boot, and the root context
holds what all of them share.

**Depends on:** ymir-core, ymir-http, ymir-oauth, ymir-vault, ymir-data (with `sea-orm`) ·
**Used by:** ymir-boot, -events, -keystore; heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | The process has a database: `RootContext::db` and `RootContext::open_database` (the pool; for Postgres, with the credentials in the vault) and the `migrations()` of modules, groups and `AgentComposer` | no |
| `grpc` | The `grpc` and `grpc_descriptors` hooks and `AgentComposer::grpc_routes` | no |
| `redis` | `RedisCacheFlush`, a seeder that empties Redis at boot, and `RootContext::cache_secrets` | no |

## Contents

| Module | What it holds |
|---|---|
| `agent_module_trait` | `AgentModuleTrait`: one slice of an agent (OAuth, the keystore, a protocol surface); every hook defaults to nothing |
| `module_group` | `ModuleGroup`: modules that are one module together, optionally under one HTTP prefix; groups nest |
| `agent_composer` | `AgentComposer`: the whole agent, read by the boot as one router, gRPC routes, workers and seeders |
| `root_context` | `RootContext`: the vault, the token validator (behind `ServiceTokenValidator` when the vault has `SERVICE_TOKEN`), whether the config file wins over the saved editable sections (`overwrite_config`) and (`sea-orm`) the database pool, built once per process |
| `config` | `ConnectionConfig` (the `connection` block: `is_prod`, `has_proxy`), `ConnectionConfigTrait`, and `RootConfigTrait` (what `connect` reads from the agent's config: connection, OAuth and, with `sea-orm`, the database) |
| `workers` | `BackgroundWorker` and `WorkerSet`: tasks that run until cancelled, waited on together and stopped with a grace period |
| `seeders` | `BootSeeder` and `BootPhase`: one-off boot tasks, before or after the servers listen |

**Entry points:** the boot builds `RootContext::connect(&config, vault)`; the agent's
`compose` returns `AgentComposer::new().register(…)` with each module, built from the root
context; the boot then mounts `http_router()`, serves `grpc_routes()`, spawns `workers()` in a
`WorkerSet` and runs `seeders()` by phase. Migrations are static (`XModule::migrations()`): the
agent lists them in foreign-key order without building any module.

## Tests

`cargo test -p ymir-module-loader` — no services needed; stub workers that stop, fail, panic or
ignore cancellation exercise `WorkerSet` and `AgentComposer`.
