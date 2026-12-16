# ymir-crypto

Keys, X.509 certificates, DIDs, JWTs and W3C Data Integrity proofs, and the `Signer`/`Verifier`
that put them together. Everything that signs or checks a signature in ymir goes through it.

**Depends on:** ymir-core, ymir-client (`client`) · **Used by:** ymir-data, -gaiax, -gnap, -issuer, -keystore, -oauth,
-oid4vc, -trust, -vault, -vc, -verifier, -wallet-client; heimdall, ds-agent (auth), fafnir

## Features

| Feature | Enables | Default |
|---|---|---|
| `sea-orm` | Column impls for what is stored as it is (`DidDocument`, `DidType`, `KeyRef`, `DbKeySource`, `Crv`, `Kty`…) | no |
| `entities` | `entities`: the wallet's records of `did` and `key` (with `sea-orm`, their tables) | no |
| `client` | Resolving `did:web` over HTTP (without it, only `did:jwk` resolves) | no |
| `mock` | `Verified::unchecked`, a `Verified` without its check, for other crates' tests | no |

## Contents

| Module | What it holds |
|---|---|
| `keys` | `PrivateKey` (signs: RSA, Ed25519), `PublicKey` (verifies: RSA, Ed25519, P-256), `Alg`, `Kty`, `Crv`, `KeyPem` (a key as the vault stores it), `KeyRef`, `KeySource`, `SigningCtx` |
| `certs` | `Certificate` (X.509: parsing, chain links, validity, thumbprint, whether it holds a private key) and `CertProfile` (what it declares under eIDAS) |
| `dids` | `Did` (`did:jwk`, `did:web`), `DidDocument` and its verification methods, `Kid` (a DID URL to a key), `DidBuilder`, `Identity` (the agent's DID, document and the reference to its signing key), and `IDENTITY_PRIVATE_KEY`, `IDENTITY_PUBLIC_KEY`, `IDENTITY_CERT` (where its key and certificate are kept in the vault) |
| `entities` | (`entities`) `did` and `key`: the wallet's records, also what its API returns. Their repositories and migrations are in ymir-data. |
| `jwt` | `Jwt<T>` (compact JWS), `JwtClaims<T>` (registered claims + body `T`), `JwtHeader`, `JwtKey`, `JwtType`, `JwtCheck` (where the key may come from: a DID, or an issuer's JWKS through `JwksSource`) |
| `integrity` | `Proofed<T>` (a document with its proofs), `Proof`, `ProofPurpose`, `Canon` (JCS form), `HashAlg` |
| `capabilities` | `Signer`, `Verifier` and `HttpSig` (RFC 9421 signatures for GNAP) |

**Entry points:** `Signer::sign_embedded` / `sign_enveloped` to sign; `Verifier::verify_embedded`
/ `verify_enveloped(jwt, JwtCheck::did(aud))` to check, which return a `Verified<T>`. Only a
`Verified` gives the document or the claims (`doc()`, `claims()`); before, they are `unverified_*`.

## Adding a signed body type

A JWT or a proofed document says what it is through its body type `T`:

1. `impl HasProofPurpose`: what the signing key must be authorised for in the DID Document
   (`AssertionMethod` for credentials, `Authentication` for proofs of possession).
2. For a JWT, `impl HasJwtType`: its `typ` (and `cty`), and `accepts_typ` if it reads others.
3. Sign with `Signer::sign_enveloped(ctx, &JwtClaims::new(body))` or `Signer::sign_embedded`;
   check with `Verifier::verify_enveloped::<T>` or `verify_embedded`. See `VcPayload` (ymir-vc)
   and `DidPossession` (ymir-oid4vc).

## Adding a key type

1. A variant in `PublicKey` (and `PrivateKey` if ymir signs with it), with its `Kty`/`Crv`.
2. Its branch in `try_from_pkcs8_pem`/`_der`, `from_safe_pem`, `parse_from_jwk`, `public_jwk`
   and `verify_bytes` (and `sign_bytes`).
3. Its algorithms in `Alg::supported()`, which is what the metadata announces.

## Tests

`cargo test -p ymir-crypto --all-features` — no services needed. The crate has no tests of its
own yet.
