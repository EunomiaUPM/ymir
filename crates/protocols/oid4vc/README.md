# ymir-oid4vc

OpenID for Verifiable Credentials as serde types: the messages of issuance (OpenID4VCI 1.0) and of
presentation (OpenID4VP 1.0), and the OpenID4VCI errors. It holds the messages only: signing,
verifying and running the flows is done by the issuer, the verifier and the wallets.

**Depends on:** ymir-core, ymir-crypto, ymir-vc · **Used by:** ymir-data, -issuer,
-verifier, -wallet-client; heimdall, ds-agent, fafnir

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | Column impls for the types stored as they are (`BuildCtx`, `VerificationStatus`) | no |
| `entities` | `entities`: the records of `issuance`, `received_verification` and `sent_verification` (with `sea-orm`, their tables) | no |

## Contents

| Module | What it holds |
|---|---|
| `issuance` | The credential offer (`CredentialOffer`, by reference or by value), the token and nonce exchange (`TokenRequest`, `TokenResponse`, `NonceResponse`), the credential request and response, the proof of possession (`DidPossession`) and the issuer's `BuildCtx` |
| `issuance::metadata` | What the issuer publishes: `IssuerMetadata` with one `CredentialConfiguration` per credential, and `AuthServerMetadata` |
| `verification` | The Authorization Request (`AuthorizationRequest`, `RequestReference`, the signed `RequestObjectPayload`; `ResolvedRequest` with the wallet's `VerifierProof`), the DCQL query, what the wallet posts back (`DirectPostPayload`, `DirectPostResponse`), `RequestPassing` and `VerificationStatus` |
| `entities` | (`entities`) `issuance` (the issuer's), `received_verification` (as verifier) and `sent_verification` (as holder, with its request object). Their repositories and migrations are in ymir-data. |
| `errors` | `CredentialError` (Credential Endpoint) and `TokenError` (Token Endpoint), each with the codes of its spec |

Only the Pre-Authorized Code flow, `jwt_vc_json` credentials with JWT proofs, and OpenID4VP
requests with `vp_token` over `direct_post` are typed in full; the rest travels as JSON.

**Entry points:** `IssuerMetadata::new` and `CredentialOffer::pre_authorized` on the issuer side;
`DcqlQuery::for_types` on the verifier side; `RequestReference::parse` and
`ResolvedRequest::by_value` / `signed` on the wallet side.

## Errors

Raise `Errors::credential_request(CredentialErrorCode::InvalidProof, "…")` (trait
`CredentialErrors`) or `Errors::token_request(TokenErrorCode::InvalidGrant, "…")` (trait
`TokenErrors`). Both answer with 400 and the `{error, error_description}` body of their spec.

## Tests

`cargo test -p ymir-oid4vc --all-features` — no services needed.
