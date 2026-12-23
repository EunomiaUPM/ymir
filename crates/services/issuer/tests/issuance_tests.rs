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

//! The issuer: what it accepts to issue, and what it asks of whoever comes for a credential.

use std::path::Path;
use std::sync::Arc;

use chrono::{Duration, Utc};
use serde_json::{Value, json};
use ymir_core::config::address::{ApiAddress, HostConfig, HostSetConfig};
use ymir_core::errors::Outcome;
use ymir_core::types::Live;
use ymir_core::utils::encode_url_safe_no_pad;
use ymir_crypto::capabilities::{Signer, Verifier};
use ymir_crypto::dids::{Did, DidBuilder, DidDocument, IDENTITY_PRIVATE_KEY, Identity};
use ymir_crypto::jwt::{JwtCheck, JwtClaims};
use ymir_crypto::keys::{KeyPem, KeyRef, PrivateKey, SigningCtx};
use ymir_issuer::IssuerTrait;
use ymir_issuer::services::oid4vci::IssuerService;
use ymir_oid4vc::entities::issuance;
use ymir_oid4vc::issuance::{
    BuildCtx, CredentialOfferPassing, CredentialRequest, DidPossession, ValidatedCredentialRequest,
};
use ymir_vault::{FileVault, VaultTrait};
use ymir_vc::types::{VcType, VcTypeConfig};
use ymir_vc::vcs::VcPayload;

const KEY: &str = include_str!("../../../protocols/crypto/tests/keys/rsa.pem");
const HOST: &str = "https://issuer.test";
const NOTE: VcType = VcType::from_static("Note");

/// An issuer of notes, and its identity.
struct Issuer {
    service: IssuerService,
    did: Did,
}

impl Issuer {
    async fn new(test: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        let vault: Arc<dyn VaultTrait> = Arc::new(FileVault::new(dir));
        let key = KeyPem::priv_from_pem(KEY).unwrap();
        vault.write(&IDENTITY_PRIVATE_KEY, &key).await.unwrap();

        let did = DidBuilder::new_jwk(KEY).build().unwrap();
        let document = DidDocument::base(&did, vec![]);
        let identity = Identity::new(did.clone(), document, KeyRef::new("identity", "0"));
        let http = HostConfig {
            protocol: "https".to_string(),
            host: "issuer.test".to_string(),
            port: None,
            internal_port: None,
        };
        let address = ApiAddress::new(HostSetConfig { http, grpc: None }, "v1");
        Self {
            service: IssuerService::new(address, vault, Live::new(identity)),
            did,
        }
    }

    async fn plan(&self, asked: &[&str]) -> Outcome<issuance::Plan> {
        let asked = asked.iter().map(|id| id.parse::<VcTypeConfig>().unwrap());
        let ctx = BuildCtx::base("ACME", None);
        let role = "/admin".parse().unwrap();
        self.service
            .build_issuance_plan(&role, "urn:issuance", ctx, asked.collect(), &[NOTE])
            .await
    }

    /// An approved issuance of a note.
    async fn issuance(&self) -> issuance::Model {
        self.plan(&["Note_jwt_vc_json"]).await.unwrap().into()
    }
}

/// The wallet that comes for the credential.
struct Wallet {
    did: Did,
    ctx: SigningCtx,
}

impl Wallet {
    fn new() -> Self {
        let key = PrivateKey::generate_ed25519();
        let jwk = encode_url_safe_no_pad(key.public_jwk().to_string());
        let did = Did::parse(&format!("did:jwk:{jwk}")).unwrap();
        let ctx = SigningCtx::new(did.clone(), key, "0".to_string());
        Self { did, ctx }
    }

    /// The claims of a good proof, to change them.
    fn proof(&self, nonce: &str) -> JwtClaims<DidPossession> {
        JwtClaims::new(DidPossession {})
            .with_iss(self.did.id())
            .with_aud(HOST)
            .with_iat(Utc::now())
            .with_nonce(nonce)
    }

    fn sign(&self, proof: &JwtClaims<DidPossession>) -> String {
        let jwt = Signer::sign_enveloped(&self.ctx, proof).unwrap();
        jwt.as_str().to_string()
    }
}

fn request(configuration: &str, proofs: &[String]) -> CredentialRequest {
    let json: Value = json!({
        "credential_configuration_id": configuration,
        "proofs": { "jwt": proofs },
    });
    serde_json::from_value(json).unwrap()
}

/// Asks for the note of `issuance` with this proof.
async fn ask(
    issuer: &Issuer,
    issuance: &issuance::Model,
    proof: String,
) -> Outcome<ValidatedCredentialRequest> {
    let request = request("Note_jwt_vc_json", &[proof]);
    let token = &issuance.token;
    issuer
        .service
        .validate_cred_req(issuance, request, token)
        .await
}

#[tokio::test]
async fn a_good_proof_says_who_the_holder_is() {
    let (issuer, wallet) = (Issuer::new("good_proof").await, Wallet::new());
    let proof = wallet.sign(&wallet.proof(&issuer.service.new_nonce()));
    let valid = ask(&issuer, &issuer.issuance().await, proof).await.unwrap();
    assert_eq!(valid.holder, wallet.did);
    assert_eq!(*valid.config.vc_type(), NOTE);
}

#[tokio::test]
async fn a_nonce_is_good_once() {
    let (issuer, wallet) = (Issuer::new("nonce_once").await, Wallet::new());
    let issuance = issuer.issuance().await;
    let proof = wallet.sign(&wallet.proof(&issuer.service.new_nonce()));
    assert!(ask(&issuer, &issuance, proof.clone()).await.is_ok());
    for proof in [proof, wallet.sign(&wallet.proof("made up"))] {
        let refused = ask(&issuer, &issuance, proof).await.err().unwrap();
        assert!(refused.reason().contains("unknown, used or expired"));
    }
}

/// OpenID4VCI 1.0 F.1.
#[tokio::test]
async fn a_proof_that_is_not_for_this_is_refused() {
    let (issuer, wallet) = (Issuer::new("wrong_proof").await, Wallet::new());
    let issuance = issuer.issuance().await;
    let good = || wallet.proof(&issuer.service.new_nonce());
    let later = Utc::now() + Duration::hours(1);
    let bare = JwtClaims::new(DidPossession {}).with_aud(HOST);
    for (what, proof) in [
        ("another audience", good().with_aud("https://other.test")),
        ("another issuer", good().with_iss("did:web:other.test")),
        ("the future", good().with_iat(later)),
        ("no nonce", bare.clone().with_iat(Utc::now())),
        ("no date", bare.with_nonce(issuer.service.new_nonce())),
    ] {
        let refused = ask(&issuer, &issuance, wallet.sign(&proof)).await;
        assert!(refused.is_err(), "{what}");
    }
}

#[tokio::test]
async fn one_proof_and_an_offered_configuration_are_needed() {
    let (issuer, wallet) = (Issuer::new("wrong_request").await, Wallet::new());
    let issuance = issuer.issuance().await;
    let proof = || wallet.sign(&wallet.proof(&issuer.service.new_nonce()));
    for request in [
        request("Other_jwt_vc_json", &[proof()]),
        request("Note_jwt_vc_json", &[]),
        request("Note_jwt_vc_json", &[proof(), proof()]),
        serde_json::from_value(json!({ "credential_configuration_id": "Note_jwt_vc_json" }))
            .unwrap(),
    ] {
        let token = &issuance.token;
        let refused = issuer.service.validate_cred_req(&issuance, request, token);
        assert!(refused.await.is_err());
    }
}

#[tokio::test]
async fn a_token_is_of_its_issuance_and_expires() {
    let (issuer, wallet) = (Issuer::new("tokens").await, Wallet::new());
    let mut issuance = issuer.issuance().await;
    let proof = || wallet.sign(&wallet.proof(&issuer.service.new_nonce()));
    let other = issuer.issuance().await.token;
    let request = request("Note_jwt_vc_json", &[proof()]);
    let refused = issuer.service.validate_cred_req(&issuance, request, &other);
    assert!(refused.await.is_err());

    for (minutes, accepted) in [(9, true), (11, false)] {
        issuance.token_issued_at = Some(Utc::now() - Duration::minutes(minutes));
        let asked = ask(&issuer, &issuance, proof()).await;
        assert_eq!(asked.is_ok(), accepted, "{minutes}");
    }
}

#[tokio::test]
async fn only_what_can_be_issued_is_planned() {
    let issuer = Issuer::new("plans").await;
    let plan = issuer
        .plan(&["Other_jwt_vc_json", "Note_jwt_vc_json", "Note_ldp_vc"])
        .await
        .unwrap();
    let planned: Vec<_> = plan
        .vc_type_config
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(planned, ["Note_jwt_vc_json"]);
    assert_eq!(plan.issuer_did, issuer.did.id());

    for (asked, why) in [
        (&["Other_jwt_vc_json"][..], "not issued here"),
        (&["Note_ldp_vc"], "format not supported"),
        (&[], "No credential requested"),
    ] {
        let refused = issuer.plan(asked).await.unwrap_err();
        assert!(refused.reason().contains(why), "{}", refused.reason());
    }
}

#[tokio::test]
async fn the_offer_carries_the_code_of_the_issuance() {
    let issuer = Issuer::new("offers").await;
    let issuance = issuer.issuance().await;
    let offer = issuer.service.get_cred_offer_data(&issuance);
    let by_value = CredentialOfferPassing::ByValue(offer);
    let uri = issuer.service.generate_issuing_uri(by_value).unwrap();
    assert!(uri.starts_with("openid-credential-offer://?credential_offer=%7B"));
    assert!(uri.contains(&issuance.pre_auth_code) && !uri.contains(&issuance.token));
}

#[tokio::test]
async fn what_it_signs_is_verified_with_its_did() {
    let issuer = Issuer::new("signs").await;
    let payload: VcPayload = serde_json::from_value(json!({
        "@context": ["https://www.w3.org/ns/credentials/v2"],
        "id": "urn:note",
        "type": ["VerifiableCredential", "Note"],
        "issuer": issuer.did.id(),
        "credentialSubject": { "id": "did:web:holder.test" },
    }))
    .unwrap();
    let jwt = issuer.service.sign_claims(&JwtClaims::new(payload)).await;
    let verified = Verifier::verify_enveloped(jwt.unwrap(), JwtCheck::did(None))
        .await
        .unwrap();
    assert_eq!(verified.signer_did().unwrap(), &issuer.did);
}
