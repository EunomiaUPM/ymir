# ymir-verifier

Presentation verifier of the agents: `VerifierTrait`, the port heimdall and ds-agent use to ask a
holder's wallet for credentials and check what it presents, and `VerifierService`, its OpenID4VP 1.0
implementation (DCQL, `direct_post`, the request by reference signed with the agent's identity key or
by value). With `gaiax`, credentials whose subject is not the holder's DID are tied to it through a
legal person.

**Depends on:** ymir-core, -crypto, -vc, -oid4vc (with `entities`), -http, -vault (-gaiax with `gaiax`)
· **Used by:** heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `gaiax` | `gx:LegalPerson` added to plans that ask for a registration number or label; self-issued legal persons and Gaia-X terms; registration numbers and labels linked by a legal person (`check_bindings`) | no |
| `mock` | `MockVerifierTrait`, for the tests of dependent crates | no |

## Contents

| Module | What it holds |
|---|---|
| (root) | `VerifierTrait` (also in `services`), `HasVerifier` |
| `http` | `VerifierRoutes`: the paths the agents' routers mount and the service builds its URIs with |
| `services` | `VerifierTrait` and, in `services::oid4vp`, `VerifierService` and `VerifierConfig` (an `ymir_core::config::address::ApiAddress` and how requests are passed) |
| `requested_vcs` | `RequestedVcs`: the credentials asked for, a config section editable at runtime (`EditableTrait`) |
| `validations` | `verify_vc` (signature, issuer, id, dates, status and whose it is), `validate_vp_holder`, `PresentedVc` / `Binding` and, with `gaiax`, `check_bindings` |

**Entry points:** `VerifierService::new(VerifierConfig::new(config.address().clone(), passing), vault, identity)` gives the
`Arc<dyn VerifierTrait>` an agent keeps; `build_vp_plan` → `generate_verification_uri` →
(`request_object`) → `verify_all`.

## Tests

`cargo test -p ymir-verifier --all-features` — no services needed.
