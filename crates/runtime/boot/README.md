# ymir-boot

What every agent binary shares: the command line, the start-up sequence, the HTTP and gRPC servers
and graceful shutdown. An agent's `main` is one call; the agent only fills in
`BootstrapServiceTrait`.

**Depends on:** ymir-core (with `loader`), ymir-client, ymir-http, ymir-vault, ymir-crypto, ymir-data (with `sea-orm`), ymir-oauth,
ymir-module-loader · **Used by:** heimdall, ds-agent (every binary)

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | The agent has a database: `migrations()`, `SetupMigrator`, `setup` migrating (`--reset`), and `RootContext::db` | no |
| `grpc` | The gRPC server, with reflection | no |
| `redis` | `RedisCacheFlush` of ymir-module-loader, and the Redis credentials in the seeds | no |

## Contents

| Item | What it is |
|---|---|
| `BootstrapServiceTrait` | What an agent fills in: `type Config` (loaded with `ConfigLoader`; it carries each crate's section: `address` of core, `connection` and what `RootConfigTrait` asks, `vault`, and `host_aliases`, none unless the config has them), `migrations()` (`sea-orm`; static, in foreign-key order), `compose()` (its modules), `seeds()` (vault files; by default `default_seeds(config)`, also at the root with `TLS_CERT`/`TLS_KEY`), `seeders()`, `banner()` |
| `AgentCli` | The command line: `start [-e config.yaml] [--overwrite-config]`, `setup [-e config.yaml] [--reset] [--overwrite-secrets]` (`--reset` with `sea-orm`); without `-e`, the config is the defaults and the environment |
| `SetupMigrator` | (`sea-orm`) The sea-orm migrator over the agent's migrations, for tests that build a database |

```rust,ignore
#[tokio::main]
async fn main() -> Outcome<()> {
    AgentCli::<HeimdallBoot>::run(SERVICE_NAME, SERVICE_BIG_NAME, env!("CARGO_PKG_VERSION")).await
}
```

**`start`:** loads the config (and logs it) → gives its host aliases to the HTTP client → picks the vault → `RootContext` (with
`overwrite_config`: the agent's editable config sections take the file's values, else the saved
ones) → runs the agent's
`BeforeServe` seeders → `compose` → the modules' `BeforeServe` seeders → spawns the HTTP server
(and gRPC), and every module's workers, in one `WorkerSet` → runs the `AfterServe` seeders → waits
for SIGINT/SIGTERM or a worker that stops on its own → stops the workers with 15 s of grace.

The HTTP server mounts the composed router, the health check (at the root and under the API
version) and a 404 fallback, with the security headers on every response
(`with_security_headers`), wrapped by `HttpTracing::wrap` (request id, span, duration). It
listens on `0.0.0.0`; TLS comes from the vault (`TLS_CERT`, `TLS_KEY`) in production without a proxy.

**`setup`:** seeds the vault (`seed_missing`, or `seed_all` with `--overwrite-secrets`) and, with `sea-orm`,
applies the migrations (`--reset` rolls everything back first, destroying data). Secrets are only written
here, never at `start`. `default_seeds` also takes the optional `secrets/service_token.txt`, the token with
which the services of one deployment call each other as root (`SERVICE_TOKEN`, ymir-oauth), and with
`redis` the optional `secrets/cache.json`, the user and password of Redis (`CACHE_CREDENTIALS`, ymir-cache).

## Tests

`cargo test -p ymir-boot` — the HTTP server as a worker; no services needed.
