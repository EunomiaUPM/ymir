# ymir-gaiax

Gaia-X credentials (ontology 2.5.0): their types, the shapes of their subjects, what Gaia-X adds to
a credential of its own, registration numbers read from eIDAS certificates, and the rules for
verifying Gaia-X presentations.

**Depends on:** ymir-core, ymir-crypto, ymir-vc · **Used by:** ymir-verifier, -wallet-client;
heimdall, ds-agent (auth), fafnir

## Contents

| Module | What it holds |
|---|---|
| `vc_types` | The `gx:` types as `const`s and their groups; `is_gaia_x`, and `GaiaXDocument::gaia_x()`, which adds Gaia-X's context and the subject's `type` to a `gx:` credential |
| `registration_number` | The subjects of `gx:VatID`, `gx:LeiCode`… and `subject_from_certificate`, which builds one from a certificate |
| `cert_numbers` | The registration numbers in a certificate's `organizationIdentifier` (ETSI EN 319 412-1) |
| `legal_person` | The subject of `gx:LegalPerson` and its addresses |
| `issuer` | The subject of `gx:Issuer` and the hash of the terms it accepts |
| `label` | The subject of `gx:LabelCredential` and the digest of the credentials it covers |
| `rules` | Which types are linked or self-issued, and `with_legal_person` for what a verifier asks |

`ComplianceRequest` (at the root): asking a Gaia-X compliance service for a credential.

**Entry points:** `VcDocumentBuilder::new(&gx::VAT_ID, …).gaia_x()` to build a Gaia-X credential;
`registration_number::subject_from_certificate` for its subject when it comes from a certificate.

## Adding a Gaia-X type

1. Its `const` in `vc_types` (and in `ALL`, and in `REGISTRATION_NUMBERS` if it is one).
2. Its subject as a serde struct in the module of its kind, with the `gx:` names of the 2.5.0 shape.
3. If it comes from a certificate, its prefix in `cert_numbers` and its branch in
   `subject_from_certificate`.

## Tests

`cargo test -p ymir-gaiax --all-features` — no services needed. The crate has no tests of its own
yet.
