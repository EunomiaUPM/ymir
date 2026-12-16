# ymir-vc

Verifiable credentials and presentations (W3C VC Data Model 1.1 and 2.0): their types, the
documents and their JWT forms, and Bitstring Status Lists. Signing and verifying them is
ymir-crypto's; the protocols that carry them are ymir-oid4vc's.

**Depends on:** ymir-core, ymir-crypto, ymir-client (`client`) · **Used by:** ymir-data, -gaiax, -gnap, -issuer,
-oid4vc, -verifier, -wallet-client; heimdall, ds-agent (auth, common), fafnir

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | Column impls for what is stored as it is (`VcType`, `VcTypeConfig`, `VcFormat`, `VcRequirement`, `EncodedVc`) | no |
| `entities` | `entities`: the wallet's record of a `vc` (with `sea-orm`, its table) | no |
| `client` | `status::VcStatusCheck`: fetching and checking the status lists a VC points to | no |

## Contents

| Module | What it holds |
|---|---|
| `types` | `VcType` (open, compared without case), `VcTypeConfig`, `VcFormat`, `VcRequirement`, `W3cDataModelVersion`, and `dataspace`: the types our data space defines |
| `vcs` | `VcDocument` and `VcDocumentBuilder`; `VcPayload` and `VcJwtClaimsBuilder`, the VC as a JWT, and `VcClaimsExt` (`vc_doc()` on its claims); `EncodedVc`, the credential as it travels and is kept (a JWT or a JSON-LD object) |
| `vps` | `VpDocument`, `PresentedCredential`; `VpPayload` and `VpJwtClaimsBuilder`, the VP as a JWT, and `VpClaimsExt` (`vp_doc()` on its claims) |
| `entities` | (`entities`) `vc`: the wallet's record of a credential, also what its API returns. Their repositories and migrations are in ymir-data. |
| `status` | `Bitstring`, the status list entries and lists, and `VcStatusCheck` (`client`) |

`Rejection` (at the root): why a presentation was rejected, as far as the holder may be told.

**Entry points:** `VcDocumentBuilder` → `VcJwtClaimsBuilder` → `Signer::sign_enveloped` to issue;
`Verifier::verify_enveloped::<VcPayload>` then `claims().vc_doc()` (with `VcClaimsExt`) to read one. A data model
version decides the JWT form (`vc` claim in 1.1, the document itself in 2.0).

## Adding a credential type

1. A `const` with `VcType::from_static("Name")` in the crate that owns it (ours in
   `types::dataspace`, Gaia-X's in ymir-gaiax), with a `///` saying what it attests.
2. If its subject has a fixed shape, a serde struct next to it (as `DataSpaceParticipant`).
3. If the ecosystem needs more in the document (a context, the subject's `type`), an extension on
   `VcDocumentBuilder` in that crate, as ymir-gaiax's `gaia_x()`.

## Tests

`cargo test -p ymir-vc --all-features` — no services needed. The crate has no tests of its own yet.
