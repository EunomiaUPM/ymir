# ymir-keystore

Versioned parameters and secrets of each user and of the agent itself, read in-process by other
crates and served under `{api}/keystore`; and, on top of the agent's own parameters, its
certificate, its editable config sections and its trust anchors.

**Depends on:** ymir-core, -data, -vault, -oauth, -module-loader, -events, -crypto, -trust,
-cache · **Used by:** heimdall, ds-agent (its `keystore` crate)

## Features

| Feature | Enables | Default |
|---|---|---|
| `mock` | mockall doubles of the repository traits | no |

## Contents

| Module | What it holds |
|---|---|
| `entities` | `Key` (`/a/b`, no `.` or `..` segments), `Entry`, `Metadata`, `Version`, commands, `PrefixFilter`, `KeystoreAuditPayload` |
| `services` | `ParameterStoreTrait` / `ParameterStore` and `SecretStoreTrait` / `SecretStore`, and their response views |
| `system` | The agent's own parameters: `IdentityStore`, `ConfigSections`, the trust anchors (`load_anchors`, `anchors_listeners`), `TrustListWorker`, `KeystoreListener` |
| `data` | `repo::traits`, `repo::sea_orm` (tables and repositories), `VaultSecretRepo`, and the migrations |
| `http` | The API below: its paths (`ParameterRoutes`, `SecretRoutes`, `SystemRoutes`, `LiveRoutes`, `IdentityRoutes`) and routers, those of `system` included (`IdentityRouter`, `ConfigSectionsRouter`) |
| `setup` | `KeystoreModule` (stores, API, workers, migrations) and `KeystoreStores` (the stores alone) |

**Entry points:** `KeystoreModule::compose(config, root, events)` in the agent that serves it,
`KeystoreStores::build(root, events)` where the stores are read in-process, and
`KeystoreModule::compose_with_stores(config, root, stores)` to serve those same stores (one secret
cache for both). Every write is audited
as a `KeystoreAuditPayload` (`keystore_<parameter|secret>s:<action>`), never with the value.

**Where things are:** a parameter is a row with its value. A secret is a row with its metadata
(version, description, who and when) and its value in the vault, whichever the agent has (files
or HashiCorp), at `<user>/<key>`. Every update says the version it read, and fails (409) when the
entry changed meanwhile.

**Who sees what:** each entry belongs to one user, who reads and writes it; only the root lists
everyone's (`user_id` filter). This is not the role tree of ymir-oauth: a role above does not see
the secrets of the ones below. The agent's own entries belong to `system` and are reached by the
root under `/system`.

**System parameters:** `/identity/certificate` (record of the certificate in use; the wallet
listens for it), `/identity/keep-test-certificate`, `/config/<section>` (each editable config section),
`/trust/anchors` (anchors set by hand) and `/trust/eu-list` (a `StoredTrustList` of ymir-trust:
anchors from the EU trusted lists, refreshed daily and when the section `trust_list` changes, cleared
when the lists are turned off). What is checked and read lives in ymir-trust; the keystore keeps
it, decides when, and reacts.

## HTTP API

Under `{api}/keystore`, behind the process's token validator.

| Method | Path | |
|---|---|---|
| GET, POST | `/parameters`, `/secrets` | The caller's entries (`prefix`, and `user_id` for the root; secrets without values); create one |
| GET, PUT, DELETE | `/parameters/{*key}`, `/secrets/{*key}` | One entry; the update takes `expectedVersion` |
| | `/system/parameters/…`, `/system/secrets/…` | The same over the agent's own entries; root only |
| GET | `/live` | Names of the editable config sections; root only |
| GET, PUT | `/live/{section}` | One section and its version; the update takes the whole section and `expectedVersion`; root only |
| GET, PUT, POST | `/identity/certificate`, `/identity/certificate/keep-test` | The certificate in use, its replacement, keeping the test one; root only |

Secret values answer as `*****`; only in-process readers get them.

## Adding an editable config section

1. Its struct implements `ymir_core::config::editable::EditableTrait` with its rules.
2. The agent keeps it in a `Live<T>` built from its config, hands clones to the services that read
   it and adds it to its `ConfigSections` (`with("name", live)`).
3. At boot, `load_saved(root.overwrite_config)`, then `KeystoreModule::with_sections`.

## Tests

`cargo test -p ymir-keystore --all-features` — no services needed (the `services` and `adapters`
tests need `mock`).

`adapters` covers the routers (parameters, system scope, identity, config sections) and the
`KeystoreListener`, with parameters in memory and a vault in a temporary folder. The identity test
uses the example certificates of ds-agent (`tests/support/certs/`, test material only).
