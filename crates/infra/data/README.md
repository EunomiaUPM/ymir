# ymir-data

Persistence: the repository traits of the shared tables, their implementation on sea-orm with its
migrations, and the generic pieces every table uses (`SeaOrmRepo`, listings, `Like`, the pool and
the `db` section); also the query and pagination types of the list endpoints, and JSON Schema
helpers. The records themselves live in their type crates, behind their `entities` feature.

**Depends on:** ymir-core; ymir-gnap and ymir-oid4vc (`received`, `sent`, `shared`), ymir-crypto and
ymir-vc (`wallet`), ymir-oauth (`oauth`), ymir-vault (`sea-orm`) · **Used by:** ymir-boot, -events,
-http (`grpc`), -keystore, -module-loader; heimdall, ds-agent, fafnir

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | `repo::sea_orm`, the migrations of the areas on, the `db` config section (`config`) and, with `api`, `SelectCursorExt` | no |
| `received`, `sent`, `shared`, `wallet` | The tables of that area: their repository traits and list filters and, with `sea-orm`, their repositories and migrations. Each turns on the `entities` of the crates its records live in (`received`/`sent`: gnap and oid4vc; `shared`: core, gnap and oid4vc; `wallet`: crypto and vc) | no |
| `api` | The list contract of the HTTP endpoints: `paginated_spec`, `query`, `BatchRequests` and, with an area, its query filters (`ParticipantFilter`, `RecvGrantFilter`, `SentGrantFilter`) | no |
| `json-schema` | `json_schema` | no |
| `oauth` | The ymir-oauth types; with `sea-orm`, `repo::sea_orm::OwnerScopeExt`: an `OwnerScope` as a `WHERE` condition over a table's owner columns. Alone it adds nothing | no |
| `mock` | mockall doubles of the repository traits | no |

No feature is on by default: each consumer asks for what it uses. Without an area, data pulls none
of the domain crates; without `sea-orm` it does not pull sea-orm; without `api` only the
repositories and the listings remain.

## Contents

| Module | What it holds |
|---|---|
| `config` | (`sea-orm`) `DatabaseConfig`, the `db` block by engine: `engine: postgres` (`PostgresConfig`: `host`, `port`, `name`) or `engine: sqlite` (`SqliteConfig`: a file `path`, or `:memory:`), each with its `url()` through `EngineConfigTrait` (its `Credentials`: `DbSecrets` for Postgres, `()` for SQLite), and `DatabaseConfig::url(vault)`, which reads the credentials only for Postgres; `DbSecrets` (Postgres `user` and `password`, kept in the vault at `DB_CREDENTIALS`) and `DatabaseConfigTrait`. `RootContext` reads them to open the pool |
| `repo::traits` | By area: one repository trait per table, with no engine (`CrudRepoTrait` plus the table's own queries, and `PagedRepoTrait` for the listed tables), and the filters of the listed ones (`RecvGrantListFilter`, `SentGrantListFilter`, `ParticipantListFilter`); with `api`, the query filter of each (`RecvGrantFilter`…), what a list endpoint reads from the query string, and its `list_filter` to the repository's |
| `repo::sea_orm` | `SeaOrmRepo<E>`: the CRUD written once for every table (and `find_one`, usable for tables of other crates), and each table's queries in `impl XRepoTrait for SeaOrmRepo<x::Entity>`; `KeysetPager`, `Like` (`contains`, `starts_with`, `below`, escaped), with `oauth`, `OwnerScopeExt`; and `UnitOfWork`: the writes of one use case in one transaction (`Executor`, the pool or that transaction, for the repositories), opened by a `UnitOfWorkFactoryTrait` (`SeaOrm…`, `Joined…`, `Autocommit…`) and run with `ScopedContextTrait::atomically` |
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

1. In the `entities/` of the crate its record belongs to (behind `entities`): the `Model` with its
   table behind `cfg_attr(feature = "sea-orm", …)`, the `Plan`, and `From<Plan> for Model`.
2. In `repo/traits/<area>/`: its trait, `CrudRepoTrait<Model, Plan>` plus its queries, and its
   double with `repo_mock!`.
3. In `repo/sea_orm/<area>/`: `impl XRepoTrait for SeaOrmRepo<x::Entity>`; the CRUD comes for free.
   A listed table adds its list filter (in `repo/traits/<area>/`) and `impl PagedRepoTrait for
   SeaOrmRepo<x::Entity>`.
4. In `migrations/<area>/`: its migration, one per table, added to the area's function.

## Tests

`cargo test -p ymir-data --all-features` — no services needed; the unit of work and the default DID
run on SQLite in memory. The tables migrate on Postgres and on SQLite.
