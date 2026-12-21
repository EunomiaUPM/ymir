# ymir-gnap

GNAP (RFC 9635) as profiled by GNAP4DS, as serde types: grant requests and responses, access
tokens, continuation and the end of the interaction, the GNAP4DS access types
(`grant_request::access`) and the GNAP error codes. It holds the messages only: signing them (HTTP
signatures) and running the flows is done by whoever uses it.

**Depends on:** ymir-core, ymir-crypto, ymir-vc · **Used by:** ymir-data, -issuer; heimdall, ds-agent

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | Column impls for the types stored as they are (`GrantStatus`, `GrantKind`, flags, methods…) | no |
| `entities` | `entities`: the records of grants, interactions and resource requests (with `sea-orm`, their tables); turns on core's `entities` | no |

## Contents

| Module | What it holds |
|---|---|
| `grant_request` | `GrantRequest` (§2) and its parts: `access` (what is asked, GNAP4DS types and `AccessNeed`), `client` (key and proof), `interact` (start and finish), the credential request |
| `grant_response` | `GrantResponse` (§3): approved, pending, processing or error; `Continuation`, `interact`, and `ErrorCode` (§3.6) with its class. As client, what to do with it: `token_answer` (`TokenAnswer`), `credential_answer` (`CredentialAnswer`) and `rotation_answer` (`RotationAnswer`, §6.1), refusal included; an answer that breaks GNAP4DS is an error |
| `access_token` | `AccessToken`, `BoundToken` and `TokenManagement` |
| `continuation` | What the client sends to continue (`ContinueRequest`, §5.1) or modify (`ModifyRequest`, §5.3) a grant |
| `finish` | How the interaction ends: the callback body (§4.2) and `InteractionFinishResponse` |
| `entities` | (`entities`) `received_grant`, `received_interaction` (as AS), `sent_grant`, `sent_interaction` (as client) and `resource_req`, with the row-to-message translations (`pending_response`, `interact_request`, `access_token`…) and back, as client (`apply_pending`, `apply_continuation`, `apply_token`). Their repositories and migrations are in ymir-data. |
| `errors` | `GnapError`, a rejection with its GNAP code, and the GNAP code for any `Errors` |

`GrantStatus` (at the root): the state of a stored grant.

**Entry points:** `GrantRequest::new_token` / `new_vc` on the client side; `GrantResponse` and
`ErrorCode::from(&errors)` on the AS side; `AccessNeed` to know what a DSP call needs and whether a
grant covers it.

## Errors

Raise `Errors::gnap(ErrorCode::InvalidContinuation, "…")` (trait `GnapErrors`) when the RFC has a
code for the case. `ErrorCode::from(&e)` keeps that code; any other error gets one from its kind,
and `code.class().status()` gives the HTTP status of the answer.

## Tests

`cargo test -p ymir-gnap --all-features` — no services needed. The crate has no tests of its own
yet.
