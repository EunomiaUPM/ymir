# ymir-issuer

Credential issuer of the agents: `IssuerTrait`, the port heimdall and ds-agent use to offer, check
and sign credentials, and `IssuerService`, its OpenID4VCI 1.0 implementation, which signs with the
agent's identity key.

**Depends on:** ymir-core, -crypto, -vc, -oid4vc (with `entities`), -vault, -cache
· **Used by:** heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `mock` | `MockIssuerTrait`, for the tests of dependent crates | no |

## Contents

| Module | What it holds |
|---|---|
| (root) | `IssuerTrait` (also in `services`), `HasIssuer` |
| `http` | `IssuerRoutes`: the paths the agents' routers mount and the service builds the offer URI and the metadata endpoints with |
| `services` | `IssuerTrait` and, in `services::oid4vci`, `IssuerService` (over an `ymir_core::config::address::ApiAddress`): issuance plan, pre-authorized offer and its URI, issuer and authorization-server metadata, token, Nonce Endpoint (in memory, five minutes, one use), credential request checks (giving an `ymir_oid4vc` `ValidatedCredentialRequest`) and signing |

**Entry points:** `IssuerService::new(config.address().clone(), vault, identity)` gives the `Arc<dyn IssuerTrait>`
an agent keeps; `build_issuance_plan` takes the requested configurations, whatever protocol brought them, and
fails if none can be issued.

## Tests

None in the crate: `cargo build -p ymir-issuer --all-features`.
