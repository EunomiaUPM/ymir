# ymir-vault

The agent's secrets: database and wallet credentials, its own key and certificate, and the domain
certificate for HTTPS. Kept in HashiCorp Vault or, in development and on edge devices, in files.

**Depends on:** ymir-core, ymir-crypto, ymir-config · **Used by:** ymir-boot, -module-loader,
-keystore, -issuer, -verifier, -wallet-client; heimdall, ds-agent

## Contents

| Module | What it holds |
|---|---|
| `vault_trait` | `VaultTrait`: `read_value`/`write_value`/`delete_value` (JSON, so it can be `dyn`), `prepare`, `seed_all`/`seed_missing`; typed `read<T>`/`write<T>` on `dyn VaultTrait` |
| `hashicorp` | `HashiCorpVault`: a KV v2 mount; the connection comes from HashiCorp's own variables (`VAULT_ADDR`, `VAULT_TOKEN`, `VAULT_CACERT`…) |
| `file` | `FileVault`: JSON files in `<seed_dir>/store`, in clear; a path with `.` or `..` segments is refused |
| `selector` | `VaultSelector::select`: HashiCorp when `is_vault_real`, files otherwise (production on files only warns) |
| `seed` | `SeedFile`: a file of `seed_dir` and the vault path it goes to; `SeedFile::common` lists what ymir's crates read |
| `text_secret` | `TextSecret`: a PEM as the object KV v2 needs |
| `has_vault` | `HasVault`: the vault for modules written as traits (fafnir's) |
| `errors` | `VaultError` and `Errors::vault(...)` |

**Entry points:** the boot calls `VaultSelector::select(config.common())` once and shares the
`Arc<dyn VaultTrait>`; services read with `vault.read::<T>(&vault.config().paths…)`. Where each
secret lives comes from the `vault` block of the config (`mount`, `seed_dir`, `paths`).

## Seeding

`setup` puts the files of `seed_dir` into the vault: `seed_missing` keeps what is already there
(also what was changed at runtime), `--overwrite-secrets` runs `seed_all`. Each agent gives its list
in `BootstrapServiceTrait::seeds`, by default `SeedFile::common`:

| File in `seed_dir` | Vault path | Required |
|---|---|---|
| `secrets/db.json` | `paths.db` | yes |
| `secrets/wallet.json` | `paths.wallet` | no |
| `secrets/{private_key,public_key,cert}.pem` | `paths.identity.*` | yes |
| `config/tls-fullchain.pem`, `config/tls-key.pem` | `paths.tls.*` (HTTPS without a proxy) | no |

Every file is read before anything is written. A missing file falls back to its `.example`, with a
warning.

## Tests

`cargo test -p ymir-vault` — no services needed.
