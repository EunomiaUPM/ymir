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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

//! Who issues and holds the credentials of these tests.

use chrono::Utc;
use serde_json::{Value, json};
use ymir_core::utils::encode_url_safe_no_pad;
use ymir_crypto::capabilities::Signer;
use ymir_crypto::dids::Did;
use ymir_crypto::jwt::JwtClaims;
use ymir_crypto::keys::{PrivateKey, SigningCtx};
use ymir_vc::vcs::VcPayload;

/// Someone with a new key and its `did:jwk`.
pub struct Party {
    pub did: Did,
    ctx: SigningCtx,
}

impl Party {
    pub fn new() -> Self {
        let key = PrivateKey::generate_ed25519();
        let jwk = encode_url_safe_no_pad(key.public_jwk().to_string());
        let did = Did::parse(&format!("did:jwk:{jwk}")).unwrap();
        let ctx = SigningCtx::new(did.clone(), key, "0".to_string());
        Self { did, ctx }
    }

    pub fn id(&self) -> &str {
        self.did.id()
    }

    /// `document` signed by this party, with the usual claims.
    pub fn sign(&self, document: Value) -> String {
        let payload: VcPayload = serde_json::from_value(document).unwrap();
        self.sign_claims(JwtClaims::new(payload).with_iat(Utc::now()))
    }

    pub fn sign_claims(&self, claims: JwtClaims<VcPayload>) -> String {
        let jwt = Signer::sign_enveloped(&self.ctx, &claims).unwrap();
        jwt.as_str().to_string()
    }
}

/// A credential `id` of `issuer`, whose subject is `subject`.
pub fn document(issuer: &Party, vc_type: &str, id: &str, subject: Value) -> Value {
    json!({
        "@context": ["https://www.w3.org/ns/credentials/v2"],
        "id": id,
        "type": ["VerifiableCredential", vc_type],
        "issuer": issuer.id(),
        "credentialSubject": subject,
    })
}
