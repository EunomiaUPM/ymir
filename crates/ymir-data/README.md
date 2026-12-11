# ymir-data

Persistence: the stored types of each table, their repository traits, and their implementation on
sea-orm with its migrations; also the listing, query and pagination types of the list endpoints,
and JSON Schema helpers.

**Depends on:** ymir-core, ymir-crypto, ymir-vc, ymir-oid4vc, ymir-gnap · **Used by:** ymir-events,
-http (`grpc`), -issuer, -keystore, -oauth, -verifier, -wallet-client; heimdall, ds-agent, fafnir

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | The tables on the entities, the migrations, `repo::sea_orm` and `SelectCursorExt` | yes |
| `mock` | mockall doubles of the repository traits | no |

Without `sea-orm` the entities are plain serde types and the crate does not pull sea-orm.

## Contents

| Module | What it holds |
|---|---|
| `entities` | One module per table, by area (`received`, `sent`, `shared`, `wallet`): the `Model`, its `Plan`, and `From<Plan> for Model` with the values made when a row is created |
| `repo::traits` | One repository trait per table, with no engine: `CrudRepoTrait` plus the table's own queries |
| `repo::sea_orm` | `SeaOrmRepo<E>`: the CRUD written once for every table, and each table's queries in `impl XRepoTrait for SeaOrmRepo<x::Entity>` |
| `migrations` | By area: `received::migrations()`, `sent::migrations()`, `wallet::migrations()`, and in `shared` one function per table |
| `paginated_spec` | `Page`, `Sort`, `Cursor`, `Paginated`: what a list endpoint takes and returns |
| `query` | `QuerySpec`, `QueryFilter` and `FilterApplier`: a list endpoint's query string, split into filter, page and sort |
| `json_schema` | JSON Schemas inferred from samples and checked against the 2020-12 meta-schema |

At the root: the listings the repositories page in the database (`ListPage`, `Listed`, the
filters and sorts) and `BatchRequests`.

**Entry points:** `SeaOrmRepo::<x::Entity>::new(db)` behind an `Arc<dyn XRepoTrait>`, and the
migration functions for the consumer's own migrator.

## Adding a table

1. In `entities/<area>/`: the `Model` with its table behind `cfg_attr(feature = "sea-orm", …)`,
   the `Plan`, and `From<Plan> for Model`.
2. In `repo/traits/<area>/`: its trait, `CrudRepoTrait<Model, Plan>` plus its queries.
3. In `repo/sea_orm/<area>/`: `impl XRepoTrait for SeaOrmRepo<x::Entity>`; the CRUD comes for free.
4. In `migrations/<area>/`: its migrations, added to the area's function.

## Tests

`cargo test -p ymir-data --all-features` — no services needed; nothing runs against a database.
The sea-orm code targets Postgres: some old migrations and one query in
`repo/sea_orm/received/grant.rs` do not run on SQLite.
