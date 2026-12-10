/*
 * Copyright (C) 2026 - Universidad Politécnica de Madrid - UPM
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use ymir_core::errors::{Errors, Outcome};
use crate::integrity::{Canon, HasProofPurpose, Proof, ProofPurpose, Proofed};
use crate::jwt::{HasJwtType, Jwt, JwtCheck};
use crate::keys::{Alg, Cryptosuite};
use serde::Serialize;
use crate::Verified;

/// Verifies documents: their embedded Data Integrity proofs or their JWT.
pub struct Verifier;

impl Verifier {
    // ===== EMBEDDED PROOF VALIDATION =============================================================

    /// Checks every proof of `value` against the proof purpose that `T` requires.
    pub async fn verify_embedded<T>(value: Proofed<T>) -> Outcome<Verified<Proofed<T>>>
    where
        T: Serialize + HasProofPurpose + Send + Sync,
    {
        Verified::verify(value, &()).await
    }

    /// Checks one [`Proof`]: its suite, `@context` and purpose, and its signature with a key
    /// authorised for `proof_purpose`.
    pub(crate) async fn verify_proof(
        canon_doc: &Canon,
        proof: &Proof,
        proof_purpose: ProofPurpose,
    ) -> Outcome<()> {
        if proof.data.r#type != "DataIntegrityProof" || proof.data.cryptosuite != Cryptosuite::EddsaJcs2022 {
            return Err(Errors::security("unexpected proof type or cryptosuite"));
        }

        if let Some(ctx) = &proof.data.ld_context
            && canon_doc.ld_context() != Some(ctx)
        {
            return Err(Errors::security("proof @context does not match document"));
        }

        if proof.data.proof_purpose != proof_purpose {
            return Err(Errors::security(
                format!(
                    "Unexpected proofPurpose: got {}, expected {}",
                    proof.data.proof_purpose, proof_purpose
                ),
            ));
        }

        let alg = Alg::from_cryptosuite(&proof.data.cryptosuite);
        let kid = &proof.data.verification_method;
        let key = kid.get_key(&proof_purpose).await?;

        let sig = proof.signature()?;

        let hash_data = proof.data.hash_data(canon_doc)?;

        key.verify_bytes(&hash_data, &sig, &alg)
    }

    // ===== ENVELOPED JWT VALIDATION ==============================================================

    /// Checks a [`Jwt`]: its `typ` ([`HasJwtType`]), its signature with a key from where `check`
    /// allows (for a DID, authorised for `T::PURPOSE`), and its audience when `check` gives one.
    pub async fn verify_enveloped<T>(jwt: Jwt<T>, check: JwtCheck) -> Outcome<Verified<Jwt<T>>>
    where
        T: HasProofPurpose + HasJwtType + Send + Sync,
    {
        Verified::verify(jwt, &check).await
    }
}
