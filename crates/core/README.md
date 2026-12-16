# ymir-core

Base of every ymir crate: the error type, shared types (access, participants, JSON-LD, secrets),
small utilities, declarative macros, typed registries and the shared HTTP client. It depends on no
other ymir crate.

**Depends on:** — · **Used by:** every ymir crate, heimdall, ds-agent, fafnir

## Features

| Feature | Enables | Default |
|---|---|---|
| `axum` | `IntoResponse` for `Errors`, `AppResult`, the `UserInfo` extractor | no |
| `sea-orm` | Column impls for the types stored as they are (`RolePath`, `Visibility`, `ParticipantType`) | no |
| `client` | The `client` module: `ClientService`, the shared pools, request bodies, `ResponseExt` | no |
| `ssrf` | `client`: `SsrfSafeClient`, an outbound client limited to public IPs (DNS pinning against rebinding, safe redirects, bounded reads) | no |
| `entities` | `entities`: the records of `participant` and `participant_relation` (with `sea-orm`, their tables) | no |
| `loader` | `config::loader`: `ConfigLoader` (defaults, then the YAML file, then the environment) and `show_table` | no |

## Contents

| Module | What it holds |
|---|---|
| `config` | What every agent's config shares. `address`: `ApiAddress` (the `address` block: its `HostSetConfig` and API version; also a peer's address), `AddressConfigTrait` (`hosts()`, `api_path()`, `base_url()`), `HostConfig`/`HostSetConfig` with their traits (`url`, `internal_url`, `authority`, `port`, `internal_port`) and `Transport`. `editable`: `EditableTrait` (a section that changes at runtime, with its rules) and `InvalidSectionError` (4520). `loader` (`loader`): `ConfigLoader`, `show_table`, `ConfigError` (5300) |
| `errors` | `Errors`, `Outcome`, `ErrorClass`, and `DomainError` for errors defined in other crates |
| `types` | `access` (users, roles, visibility), `participants`, `jsonld`, `one_or_many`, `secret`, `SecretPath` (where a secret of type `T` is kept in the vault) and `TextSecret`, and `Live` (a value replaced at runtime, shared by its clones) |
| `entities` | (`entities`) `participant` and `participant_relation`: `Model`, `Plan` and `From<Plan>`. Their repositories and migrations are in ymir-data. |
| `utils` | URNs and URLs, headers, files and env, base64/hex and serde helpers, tokens, required fields |
| `macros` | `urn_id!`, `str_id!`, `impl_serde_via_str!`, `impl_str_enum!`, `impl_seaorm_via_str!` (exported at the root) |
| `registry` | `Registry` and `MultiRegistry`: runtime extension points that record who registered what |
| `client` | (`client`) `ClientService` with retries, circuit breaker and tracing; `http_client()` and the other pools. `ssrf` (`ssrf`): `SsrfSafeClient`, `SsrfSafeDnsResolver` and `DnsSafetyError` (4310, 4320, 1110) |

**Entry points:** `Errors` / `Outcome` everywhere; `UserInfo` for who is acting; `http_client()`
for outbound calls.

## Adding a config section

1. In the crate that reads it, in its `config/` folder: a struct with `Deserialize`, `Serialize`,
   `Default` and `#[serde(default)]`, and an `XConfigTrait { fn x(&self) -> &XConfig; }` beside it.
2. The agent adds the field to its config (which implements `ConfigLoader`) and the trait; services
   get the section. A variable `PREFIX__X__FIELD` sets `x.field`; one that matches no key fails the
   load (5300), a YAML key that matches no field is ignored.
3. If it changes at runtime: the agent keeps it in a `Live<XConfig>` and `XConfig` implements
   `EditableTrait` (see ymir-keystore, «Adding an editable config section»).

## Adding a domain error

An error that belongs to one crate lives in that crate, not in `Errors`:

1. In the crate's `errors.rs`, a type with `Display` and `std::error::Error`.
2. `impl DomainError` for it: its `class()` (from which the HTTP, GNAP and gRPC answers come), its
   `code()` and its `message()`.
3. An extension trait on `Errors` (`fn vault(reason) -> Errors { Errors::domain(...) }`) so callers
   write `Errors::vault("…")`. See `ymir-vault/src/errors.rs`.
4. Callers that need the concrete type use `err.downcast::<VaultError>()` or `err.is::<VaultError>()`.
5. Pick its `code()` from the free ones in its range (below), and add it to the table.

## Error codes

The `error_code` of the `ErrorInfo`; each one means a single thing.

| Range | Kind | Codes |
|---|---|---|
| 1xxx | A call to another service failed (`PetitionError`) | 1100 network (1110 `DnsSafetyError`, a target host not resolved, ymir-core `client`) · 1200 unexpected status · 1300 reading the body · 1400 deserializing the body · 1500 serializing what we send · 1600 a third party failed (it answered 5xx; `RelayedError`, 502, who in the reason; passed on as it is up the chain) · 1700 too many calls in flight · 1800 circuit open |
| 2xxx | The other party answered wrongly (domain errors) | 2100 `WalletError` (ymir-wallet-client) · 2200 provider · 2300 consumer (reserved) · 2400 authority (auth's `PeerError`) |
| 3xxx | Something is missing | 3100 `MissingAction` unclassified · 3110 token · 3120 wallet · 3130 DID · 3140 onboarding · 3150 key · 3160 credentials · 3200 `MissingResource` |
| 4xxx | What the client sends, or security | 4100 format unknown · 4110 format of what we received from a call · 4120 format of the request · 4200 unauthorized · 4300 forbidden (`DnsSafetyError`, ymir-core `client`: 4310 target host blocked · 4320 it resolves to a private IP) · 4400 security (4401 untrusted OpenID4VP request, ymir-oid4vc; `TrustError`, ymir-trust: 4410 untrusted chain · 4420 revoked · 4430 revocation not known · 4440 not qualified) · 4500 validation (4510–4514 `Rejection` of a credential, ymir-vc) · 4520 `InvalidSectionError`, a config section that breaks a rule · 4600 `CredentialError` (ymir-oid4vc) · 4610 `TokenError` (ymir-oid4vc) · 4620 `AuthorizationError`, a wallet's refusal (ymir-oid4vc) · 4700 reserved for the VDS PoC's `VerificationCause` (4710 content · 4720 chain · 4730 VAD · 4740 binding · 4750 authorization · 4760 time) · 4800 `GnapError` (ymir-gnap) · 4900 `KeystoreError` (ymir-keystore: 4910 not found · 4920 already exists · 4930 version conflict) |
| 5xxx | Internal | 5100 database · 5200 not implemented · 5300 env var (`config::loader`) · 5510 read · 5520 write · 5530 parse · 5600 `VaultError` (ymir-vault) · 5700 `CacheError` (ymir-cache) |
| 6000 | Unexpected | `CrazyError` |

## Tests

`cargo test -p ymir-core --all-features` — no services needed.
