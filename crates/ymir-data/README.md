# ymir-data

Persistence: the stored types of each table, their repository traits, and their implementation on
sea-orm with its migrations; also the listing, query and pagination types of the list endpoints,
and JSON Schema helpers.

**Depends on:** ymir-core, ymir-crypto, ymir-vc, ymir-oid4vc, ymir-gnap, ymir-oauth (`oauth`), ymir-vault (`sea-orm`) · **Used by:** ymir-events,
-http (`grpc`), -issuer, -keystore, -oauth, -verifier, -wallet-client; heimdall, ds-agent, fafnir

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | The tables on the entities, the migrations, `repo::sea_orm`, the `db` config section (`config`) and, with `api`, `SelectCursorExt` | no |
| `api` | The list contract of the HTTP endpoints: `paginated_spec`, `query` and `BatchRequests` | no |
| `json-schema` | `json_schema` | no |
| `oauth` | The ymir-oauth types; with `sea-orm`, `repo::sea_orm::OwnerScopeExt`: an `OwnerScope` as a `WHERE` condition over a table's owner columns. Alone it adds nothing | no |
| `mock` | mockall doubles of the repository traits | no |

No feature is on by default: each consumer asks for what it uses. Without `sea-orm` the entities
are plain serde types and the crate does not pull sea-orm; without `api` only the entities, the
repositories and the listings remain.

## Contents

| Module | What it holds |
|---|---|
| `config` | (`sea-orm`) `DatabaseConfig`, the `db` block by engine: `engine: postgres` (`PostgresConfig`: `host`, `port`, `name`) or `engine: sqlite` (`SqliteConfig`: a file `path`, or `:memory:`), each with its `url()` through `EngineConfigTrait` (its `Credentials`: `DbSecrets` for Postgres, `()` for SQLite), and `DatabaseConfig::url(vault)`, which reads the credentials only for Postgres; `DbSecrets` (Postgres `user` and `password`, kept in the vault at `DB_CREDENTIALS`) and `DatabaseConfigTrait`. `RootContext` reads them to open the pool |
| `entities` | One module per table, by area (`received`, `sent`, `shared`, `wallet`): the `Model`, its `Plan`, `From<Plan> for Model` with the values made when a row is created, and the `ListFilter` of the tables that are listed |
| `repo::traits` | One repository trait per table, with no engine: `CrudRepoTrait` plus the table's own queries, and `PagedRepoTrait` for the listed tables |
| `repo::sea_orm` | `SeaOrmRepo<E>`: the CRUD written once for every table, and each table's queries in `impl XRepoTrait for SeaOrmRepo<x::Entity>`; `KeysetPager`, `Like` (`contains`, `starts_with`, `below`, escaped) and, with `oauth`, `OwnerScopeExt` |
| `migrations` | By area: `received::migrations()`, `sent::migrations()`, `wallet::migrations()`, and in `shared` one function per table |
| `paginated_spec` | `Page`, `Sort`, `Cursor`, `Paginated`: what a list endpoint takes and returns |
| `query` | `QuerySpec`, `QueryFilter` and `FilterApplier`: a list endpoint's query string, split into filter, page and sort |
| `json_schema` | JSON Schemas inferred from samples and checked against the 2020-12 meta-schema |

At the root: what the repositories page in the database by (`ListPage`, `Keyset`, `Listed`,
`ListSort`) and `BatchRequests`. The API page becomes a `ListPage` in one place, `Page::list_page`, and
both `KeysetPager` and `SelectCursorExt` resume on the same keyset condition.

**Entry points:** `SeaOrmRepo::<x::Entity>::new(db)` behind an `Arc<dyn XRepoTrait>`, and the
migration functions for the consumer's own migrator.

## Adding a table

1. In `entities/<area>/`: the `Model` with its table behind `cfg_attr(feature = "sea-orm", …)`,
   the `Plan`, and `From<Plan> for Model`.
2. In `repo/traits/<area>/`: its trait, `CrudRepoTrait<Model, Plan>` plus its queries, and its
   double with `repo_mock!`.
3. In `repo/sea_orm/<area>/`: `impl XRepoTrait for SeaOrmRepo<x::Entity>`; the CRUD comes for free.
   A listed table adds its `ListFilter` and `impl PagedRepoTrait for SeaOrmRepo<x::Entity>`.
4. In `migrations/<area>/`: its migrations, added to the area's function.

## Tests

`cargo test -p ymir-data --all-features` — no services needed; nothing runs against a database.
The sea-orm code targets Postgres: some old migrations and one query in
`repo/sea_orm/received/grant.rs` do not run on SQLite.
