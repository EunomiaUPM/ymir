# ymir-cache

Caches. `TtlMap` is a map in process memory whose entries expire, with a maximum size; with
`entity`, caches of one entity type in memory, Redis or nowhere, chosen by config.

**Depends on:** ymir-core · **Used by:** ymir-client (`ssrf`), -crypto, -trust, -issuer, -keystore (`TtlMap`); ds-agent
(entity caches)

## Features

| Feature | Enables | Default |
|---|---|---|
| `entity` | `entity`: `EntityCacheTrait`, `LookupCacheTrait`, `MemoryCache`, `NoopCache`, `CacheConfig`, `CacheSecrets`, `CacheError` | no |
| `redis` | `entity::RedisCache` (needs the RedisJSON module), and `entity` | no |

Without features only `TtlMap` is built, with the standard library alone.

## Contents

| Module | What it holds |
|---|---|
| `ttl_map` | `TtlMap<K, V>`: `insert` (the map's lifetime), `insert_for` (its own), `get`, `remove`; when full, the expired entries go, then the one that expires first |
| `entity` | The entity cache: single entries, a "main" one per key, a sorted collection and the children of a parent; `CacheConfig::build::<D>(namespace, entity, secrets)` gives an `Arc<dyn EntityCacheTrait<D>>` |

**Entry points:** a service that remembers something for a while holds a `TtlMap` (seen nonces,
OCSP answers, a read-through L1). An agent that caches entities embeds a `CacheConfig` in its
config and builds one cache per entity type:

```yaml
cache:
  backend: memory        # none | memory | redis
  ttl_secs: 86400
  max_entries: 10000
  host: localhost        # with redis
  port: 6379
```

The user and password of Redis are in the vault (`CACHE_CREDENTIALS`: `{"user": …, "password": …}`), and go to
`build` and `redis_url`; without them, Redis without authentication. The boot seeds them from `secrets/cache.json`, and
`RootContext::cache_secrets` (ymir-module-loader) reads them.

`memory` needs nothing running, but each process keeps its own and loses it on restart; `redis`
is shared by every replica. The database stays the source of truth, and cached entities are not
scoped by owner: what is read still goes through the service's scope checks.

## Tests

None here: `TtlMap` is exercised through its users' tests (keystore).
