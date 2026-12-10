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

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::RwLock;

use chrono::{DateTime, Duration, Utc};

use async_trait::async_trait;
use tracing::info;
use urlencoding;

use super::super::IssuerTrait;
use super::IssuerConfig;
use ymir_config::traits::HostsConfigTrait;
use ymir_config::types::HostType;
use ymir_core::errors::CredentialErrorCode::{
    InvalidCredentialRequest, InvalidNonce, InvalidProof, UnknownCredentialConfiguration,
};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::oauth::RolePath;
use ymir_core::utils::{create_opaque_token, is_active};
use ymir_crypto::PemHelper;
use ymir_crypto::Verified;
use ymir_crypto::capabilities::{Signer, Verifier};
use ymir_crypto::dids::Did;
use ymir_crypto::jwt::{Jwt, JwtClaims, JwtHeaderTrait};
use ymir_crypto::keys::{PrivateKey, SigningCtx};
use ymir_data::entities::shared::issuance;
use ymir_gnap::grant_request::GrantRequestKind;
use ymir_gnap::grant_request::client::{Client, KeyMaterial};
use ymir_oid4vc::issuance::build_ctx::BuildCtx;
use ymir_oid4vc::issuance::{
    AuthServerMetadata, CredReqProof, CredentialRequest, DidPossession, IssuerMetadata,
    IssuingToken, VcCredOffer, VcTransmissionOffer,
};
use ymir_vault::{VaultService, VaultTrait};
use ymir_vc::{VcPayload, VcType, VcTypeConfig};
use ymir_wallet_client::types::Identity;

/// How long a nonce of the Nonce Endpoint is good for.
const NONCE_LIFETIME: Duration = Duration::minutes(5);

/// Core Implementation of the OpenID4VCI (v1.0) Credential Issuer Service.
///
/// Implements the OpenID for Verifiable Credential Issuance v1.0 specification.
/// Backed by a configured server environment, an active decentralized Identity reference (DID/Keys),
/// and an abstraction over an unsealed secret storage Vault.
pub struct IssuerService {
    config: IssuerConfig,
    identity: Arc<RwLock<Identity>>,
    vault: Arc<VaultService>,
    /// Nonces of the Nonce Endpoint and when they expire. In memory: lost on restart, and one
    /// instance only (the wallet then asks for another).
    nonces: Mutex<HashMap<String, DateTime<Utc>>>,
}

impl IssuerService {
    pub fn new(
        config: IssuerConfig,
        vault: Arc<VaultService>,
        identity: Arc<RwLock<Identity>>,
    ) -> Self {
        Self {
            config,
            vault,
            identity,
            nonces: Mutex::new(HashMap::new()),
        }
    }

    /// Whether `nonce` came from the Nonce Endpoint and is still good; it is spent either way.
    fn take_nonce(&self, nonce: &str) -> bool {
        let mut nonces = self.nonces.lock().unwrap_or_else(|e| e.into_inner());
        nonces
            .remove(nonce)
            .is_some_and(|expiry| expiry > Utc::now())
    }
}

#[async_trait]
impl IssuerTrait for IssuerService {
    async fn build_issuance_plan(
        &self,
        role: &RolePath,
        id: &str,
        grant_request_kind: GrantRequestKind,
        client: Client,
        available_vcs: &[VcType],
    ) -> Outcome<issuance::Plan> {
        let vc_req = match grant_request_kind {
            GrantRequestKind::AccessToken { .. } => {
                return Err(Errors::format(
                    BadFormat::Received,
                    "Unable to issue tokens, just credentials",
                    None,
                ));
            }
            GrantRequestKind::CredentialRequest { credential_request } => credential_request,
        };

        let participant_nick = client.class_id.as_deref().ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "Missing field class_id in the petition",
                None,
            )
        })?;

        let vc_configs: Vec<VcTypeConfig> = vc_req
            .credential_configurations
            .into_iter()
            .filter(|vc| vc.is_supported())
            .filter(|vc| available_vcs.contains(vc.vc_type()))
            .collect();

        let cert = match client.key.material {
            KeyMaterial::Jwk { .. } => None,
            KeyMaterial::Cert { cert } => Some(cert),
        };
        let aud = self.config.get_host(HostType::Http);

        let build_ctx = BuildCtx::base(participant_nick, cert);

        let lock = self.identity.read().await;
        let issuer_did = lock.did().id().to_string();

        let issuance = issuance::Plan {
            role: role.clone(),
            id: id.to_string(),
            subject_name: participant_nick.to_string(),
            vc_type_config: vc_configs,
            build_ctx,
            aud,
            issuer_did,
        };

        Ok(issuance)
    }

    fn get_cred_offer_data(&self, model: &issuance::Model) -> VcCredOffer {
        info!("Retrieving credential offer data");

        VcCredOffer::pre_authorized(
            self.config.get_host(HostType::Http),
            &model.pre_auth_code,
            &model.vc_type_config,
        )
    }

    fn generate_issuing_uri(&self, offer_type: VcTransmissionOffer) -> Outcome<String> {
        let api_path = self.config.get_api_path();
        let host = format!(
            "{}{}/issuer",
            self.config.get_host(HostType::Http),
            api_path,
        );

        match offer_type {
            VcTransmissionOffer::ByReference(id) => {
                let credential_offer_endpoint = format!("{}/credentialOffer?id={}", host, id);
                let encoded = urlencoding::encode(&credential_offer_endpoint);

                let uri = format!(
                    "openid-credential-offer://?credential_offer_uri={}",
                    encoded
                );
                info!("Issuing uri (by reference): {uri}");
                Ok(uri)
            }
            VcTransmissionOffer::ByValue(cred_offer) => {
                let json_string = serde_json::to_string(&cred_offer)?;

                let encoded_json = urlencoding::encode(&json_string);

                let uri = format!(
                    "openid-credential-offer://?credential_offer={}",
                    encoded_json
                );
                info!("Issuing uri (embedded/by value): {uri}");
                Ok(uri)
            }
        }
    }

    fn get_issuer_metadata(&self, vcs: &[VcType]) -> IssuerMetadata {
        let (host, api_path) = self.metadata_hosts();
        IssuerMetadata::new(&host, &api_path, vcs)
    }

    fn get_oauth_server_data(&self) -> AuthServerMetadata {
        let (host, api_path) = self.metadata_hosts();
        AuthServerMetadata::new(&host, &api_path)
    }

    fn get_token(&self, model: &issuance::Model) -> IssuingToken {
        info!("Giving token");
        IssuingToken::new(
            &model.token,
            Some(model.nonce.clone()),
            model.token_expiration as u32,
        )
    }

    fn new_nonce(&self) -> String {
        let nonce = create_opaque_token();
        let now = Utc::now();
        let mut nonces = self.nonces.lock().unwrap_or_else(|e| e.into_inner());
        nonces.retain(|_, expiry| *expiry > now);
        nonces.insert(nonce.clone(), now + NONCE_LIFETIME);
        nonce
    }
    async fn validate_cred_req(
        &self,
        issuance: &issuance::Model,
        cred_req: CredentialRequest,
        token: &str,
    ) -> Outcome<(Did, VcTypeConfig)> {
        info!("Validating credential request");

        if issuance.token != token {
            return Err(Errors::forbidden("token does not match", None));
        }
        let vc_config = requested_config(issuance, &cred_req)?;

        let proof = proof_jwt(cred_req)?;
        let proof = Verifier::verify_enveloped(proof, Some(issuance.aud.clone()))
            .await
            .map_err(|e| invalid_proof(e.reason()))?;
        validate_did_possession(&proof, issuance, |nonce| self.take_nonce(nonce))?;

        Ok((proof.kid()?.did().clone(), vc_config))
    }

    async fn sign_claims(&self, claims: &JwtClaims<VcPayload>) -> Outcome<Jwt<VcPayload>> {
        info!("Issuing credential");

        let (did, key_ref) = {
            let identity = self.identity.read().await;
            (identity.did().clone(), identity.key_ref().clone())
        };
        let pem_helper: PemHelper = self.vault.read(None, key_ref.internal()).await?;
        let key = PrivateKey::try_from(pem_helper)?;
        let sig_ctx = SigningCtx::new(did, key, key_ref.fragment().to_string());

        Signer::sign_enveloped(&sig_ctx, claims)
    }
}

// ===== Internal helpers ======================================================

impl IssuerService {
    fn metadata_hosts(&self) -> (String, String) {
        let host = self.config.get_host(HostType::Http);
        let api_path = format!("{}/issuer", self.config.get_api_path());
        (host, api_path)
    }
}

// ===== Free helpers ==========================================================

/// The configuration asked for, which must be one of those offered.
fn requested_config(
    issuance: &issuance::Model,
    cred_req: &CredentialRequest,
) -> Outcome<VcTypeConfig> {
    let vc_config = cred_req
        .credential_configuration_id
        .clone()
        .ok_or_else(|| {
            Errors::credential_request(
                InvalidCredentialRequest,
                "Credential configuration id missing",
            )
        })?;
    if !issuance.vc_type_config.contains(&vc_config) {
        return Err(Errors::credential_request(
            UnknownCredentialConfiguration,
            "Credential config does not match",
        ));
    }
    Ok(vc_config)
}

/// The proof of possession, only as a JWT: one in `proofs` (1.0) or in `proof` (drafts), never
/// both. No batch issuance, so a single proof.
fn proof_jwt(cred_req: CredentialRequest) -> Outcome<Jwt<DidPossession>> {
    let wrong_method = || invalid_proof("Proof method does not match with requested one");
    let jwt = match (cred_req.proof, cred_req.proofs) {
        (Some(_), Some(_)) => {
            return Err(Errors::credential_request(
                InvalidCredentialRequest,
                "proof and proofs are mutually exclusive",
            ));
        }
        (Some(CredReqProof::Jwt { jwt }), None) => jwt,
        (Some(_), None) => return Err(wrong_method()),
        (None, Some(proofs)) => match proofs.jwt.as_deref() {
            Some([jwt]) => jwt.clone(),
            Some(_) => return Err(invalid_proof("One JWT proof expected")),
            None => return Err(wrong_method()),
        },
        (None, None) => return Err(invalid_proof("Proof missing in request")),
    };
    Jwt::<DidPossession>::parse(&jwt).map_err(|e| invalid_proof(e.reason()))
}

fn invalid_proof(reason: impl Into<String>) -> Errors {
    Errors::credential_request(InvalidProof, reason)
}

/// OpenID4VCI 1.0 F.1: the `c_nonce` echoed (the issuance's, given with the token, or a fresh one
/// of the Nonce Endpoint), `iat` present and not in the future, and `iss`, if any, the wallet
/// that signed.
fn validate_did_possession(
    proof: &Verified<Jwt<DidPossession>>,
    issuance: &issuance::Model,
    fresh_nonce: impl FnOnce(&str) -> bool,
) -> Outcome<()> {
    info!("Validating proof of possession");

    match proof.claims().nonce() {
        Some(nonce) if nonce == issuance.nonce || fresh_nonce(nonce) => {}
        Some(_) => {
            let reason = "Proof nonce is unknown, used or expired";
            return Err(Errors::credential_request(InvalidNonce, reason));
        }
        None => return Err(invalid_proof("Proof lacks the c_nonce")),
    }

    let iat = proof
        .claims()
        .iat()
        .ok_or_else(|| invalid_proof("Proof lacks iat"))?;
    is_active(iat).map_err(|e| invalid_proof(e.reason()))?;

    if let Some(iss) = proof.claims().iss() {
        if iss != proof.kid()?.did().id() {
            return Err(invalid_proof("Proof iss is not the key's DID"));
        }
    }
    Ok(())
}
