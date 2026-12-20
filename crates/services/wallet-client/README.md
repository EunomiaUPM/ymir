# ymir-wallet-client

Client side of the agent's wallet (fafnir): `WalletTrait`, the port the agents use for their
identity, DIDs, keys, credentials and the OID4VCI/OID4VP flows, and `FafnirService`, its
implementation over a fafnir wallet's API. Also the wallet module and, with `axum`, its router.

**Depends on:** ymir-core, -client, -crypto and -vc (with `entities`), -vault, -oid4vc (-http with `axum`, -gaiax with
`gaiax`)
· **Used by:** heimdall, ds-agent, fafnir (types)

## Features

| Feature | Enables | Default |
|---|---|---|
| `axum` | `WalletRouter`: the wallet API of the agent's console and the public `did:web` document | no |
| `gaiax` | `WalletTrait::request_compliance`: Gaia-X compliance through the wallet | no |
| `mock` | `MockWalletTrait`, for the tests of dependent crates | no |

## Contents

| Module | What it holds |
|---|---|
| (root) | `WalletModuleTrait` (what the agent's API does with its wallet), `HasWallet`, `WalletError` / `Errors::wallet(...)` (2100) |
| `config` | `WalletConfig` (which wallet, and its `ApiAddress`: `wallet_api_url()` is `<host>/api/<version>`, `wallet_endpoint(route, params)` the URL of a route in it), `DidConfig` (`did:jwk` or `did:web`) and their traits |
| `http` | `WalletRoutes`, the paths of the wallet API (always, for whoever calls them), and with `axum` `WalletRouter`, which serves them |
| `services` | `WalletTrait` (also at the root) and, in `services::fafnir`, `FafnirService`, `FafnirConfig` and `FafnirRoutes`, the paths of fafnir's own API, which fafnir serves from here: at boot it takes the wallet's default DID as the identity, or registers the vault's key and certificate when the wallet has none; ids are percent-encoded in the URLs |
| `types` | `WalletInfo`, `DidSearch`, `Oid4vcUri`, `PresentationChoice`, `PresentRequest`, `PresentationPreview`, `HeldCredential` |

**Entry points:** `FafnirService::new(config, vault, services)` gives the `Arc<dyn WalletTrait>`
an agent keeps; `get_identity()` is the identity the issuer and verifier sign with;
`rebind_identity()` takes a new key and certificate from the vault (the keystore's
`/identity/certificate` listener calls it).

## Tests

None in the crate: `cargo build -p ymir-wallet-client --all-features`.
