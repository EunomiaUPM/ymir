# ymir-vault

Where the agent keeps its secrets: HashiCorp Vault or, in development and on edge devices, files.
Generic: it reads and writes typed `SecretPath`s (ymir-core), and each crate declares the secrets
it uses next to their type (the identity in ymir-crypto, the database credentials in ymir-data,
TLS in ymir-boot).

**Depends on:** ymir-core, ymir-crypto · **Used by:** ymir-boot, -module-loader,
-keystore, -issuer, -verifier, -wallet-client; heimdall, ds-agent

## Contents

| Module | What it holds |
|---|---|
| `config` | `VaultConfig` (the `vault` block: the `backend`, `hashicorp` with its `mount` or `file` with its `dir`, and the `seed_dir` of `setup`), `VaultBackend`, and `VaultConfigTrait` (with `open_vault`) |
| `vault_trait` | `VaultTrait`: `read_value`/`write_value`/`delete_value` (JSON, so it can be `dyn`), `prepare`, `seed_all`/`seed_missing`; typed `read`/`write` over a `SecretPath<T>` on `dyn VaultTrait` |
| `hashicorp` | `HashiCorpVault`: a KV v2 mount; the connection comes from HashiCorp's own variables (`VAULT_ADDR`, `VAULT_TOKEN`, `VAULT_CACERT`…) |
| `file` | `FileVault`: JSON files under its `dir`, in clear; a path with `.` or `..` segments is refused |
| `seed` | `SeedFile`: a file of `seed_dir` and the `SecretPath` it goes to |
| `has_vault` | `HasVault`: the vault for modules written as traits (fafnir's) |
| `errors` | `VaultError` and `Errors::vault(...)` |

**Entry points:** the boot calls `config.open_vault(is_prod)` once (production on files only
warns) and shares the `Arc<dyn VaultTrait>`; services read with `vault.read(&SOME_SECRET)`, the
same path for both backends.

## Seeding

`setup` puts the files of `seed_dir` into the vault: `seed_missing` keeps what is already there
(also what was changed at runtime), `--overwrite-secrets` runs `seed_all`. Each agent gives its list
in `BootstrapServiceTrait::seeds`, by default ymir-boot's `default_seeds(config)`:

| File in `seed_dir` | Secret | Required |
|---|---|---|
| `secrets/db.json` | `DB_CREDENTIALS` (ymir-data; with `sea-orm`, only for `engine: postgres`): `user`, `password` | yes |
| `secrets/{private_key,public_key,cert}.pem` | `IDENTITY_*` (ymir-crypto) | yes |
| `config/tls-fullchain.pem`, `config/tls-key.pem` | `TLS_CERT`, `TLS_KEY` (ymir-boot; HTTPS without a proxy) | no |
| `secrets/service_token.txt` | `SERVICE_TOKEN` (ymir-oauth; the services of one deployment call each other as `system`, root, with it; 32+ characters or the boot fails) | no |

Every file is read before anything is written. A missing file falls back to its `.example`, with a
warning.

## Tests

`cargo test -p ymir-vault` — no services needed.
