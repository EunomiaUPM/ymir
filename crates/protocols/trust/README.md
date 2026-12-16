# ymir-trust

Whether a certificate chain reaches a trust anchor and whether its links are revoked, and the EU
trusted lists (ETSI TS 119 612) anchors come from. Pure logic plus the downloads it needs: no
database, bus or workers. ymir-keystore keeps the anchors and refreshes the lists; heimdall checks
the certificates participants present.

**Depends on:** ymir-core, ymir-client, ymir-crypto, ymir-cache · **Used by:** ymir-keystore, heimdall

## Contents

| Module | What it holds |
|---|---|
| `anchors` | `TrustAnchor`, how one is stored (`AnchorEntry`), and `assemble()` (anchors set by hand plus those of the EU lists) |
| `cert` | `CertTrustTrait` and `ChainValidator`, `CertDecision` and its `require_*` checks, `TrustMode` and `RevocationUnknown` (how a caller applies them: light or strict, revocation not known), `TrustNotice` (tells, never refuses), `CertificateInfo` |
| `errors` | `TrustError` (4410 untrusted chain · 4420 revoked · 4430 revocation not known · 4440 not qualified) and `TrustErrors` on `Errors` |
| `revocation` | `RevocationChecker`: OCSP first, the CRL when OCSP gives no answer; answers kept until their `nextUpdate` |
| `trustlist` | `TrustList::parse()` (a LOTL or a national list), `TrustListConfig` (which services count, `validate()`), `StoredTrustList` (what the keystore keeps: `read()`, `next_step()`, `cleared()`) |

**Entry points:** `ChainValidator::new(anchors).with_revocation(checker)` checks a chain against the
anchors of a `Live<Vec<TrustAnchor>>`; the caller decides what to refuse with `CertDecision::require_*`. The keystore
loads a `Live<Vec<TrustAnchor>>` with `assemble()` and refreshes the EU lists with `StoredTrustList::next_step()`
and `read()`.

The XAdES signature of the trusted lists is not verified yet (the HTTPS of the download is trusted
instead); see the TODO in `trustlist`.

## Adding an anchor source

1. Keep the list in a `Live<Vec<TrustAnchor>>` (`ymir_core::types::Live`): fixed, or set again from
   wherever the anchors live each time they change (as the keystore does).
2. Pass a clone to `ChainValidator::new`; it reads the list in use on every check.

## Tests

No tests in the crate yet: `cargo build -p ymir-trust`.
