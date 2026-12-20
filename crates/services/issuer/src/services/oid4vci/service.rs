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

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use tracing::{info, warn};
use urlencoding;

use crate::IssuerTrait;
use crate::http::IssuerRoutes;
use ymir_cache::TtlMap;
use ymir_core::config::address::{AddressConfigTrait, ApiAddress, HostSetConfigTrait, Transport};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::Live;
use ymir_core::types::access::RolePath;
use ymir_core::utils::{create_opaque_token, ensure_active};
use ymir_crypto::Verified;
use ymir_crypto::capabilities::{Signer, Verifier};
use ymir_crypto::dids::{IDENTITY_PRIVATE_KEY, Identity};
use ymir_crypto::jwt::{Jwt, JwtCheck, JwtClaims, JwtHeaderTrait};
use ymir_crypto::keys::{PrivateKey, SigningCtx};
use ymir_oid4vc::entities::issuance;
use ymir_oid4vc::errors::CredentialErrorCode::{
    InvalidCredentialRequest, InvalidNonce, InvalidProof, UnknownCredentialConfiguration,
};
use ymir_oid4vc::errors::CredentialErrors;
use ymir_oid4vc::issuance::metadata::{AuthServerMetadata, IssuerMetadata};
use ymir_oid4vc::issuance::{BuildCtx, ValidatedCredentialRequest};
use ymir_oid4vc::issuance::{
    CredentialOffer, CredentialOfferPassing, CredentialRequest, DidPossession, TokenResponse,
};
use ymir_vault::VaultTrait;
use ymir_vc::types::{VcType, VcTypeConfig};
use ymir_vc::vcs::VcPayload;

/// How long a nonce of the Nonce Endpoint is good for.
const NONCE_LIFETIME: Duration = Duration::from_secs(300);
/// Most nonces kept; when full, the ones that expire first go.
const MAX_NONCES: usize = 10_000;

/// [`IssuerTrait`] over OpenID4VCI 1.0, signing with the agent's identity.
pub struct IssuerService {
    address: ApiAddress,
    identity: Live<Identity>,
    vault: Arc<dyn VaultTrait>,
    /// Nonces of the Nonce Endpoint and when they expire. In memory: lost on restart, and one
    /// instance only (the wallet then asks for another).
    nonces: TtlMap<String, ()>,
}

impl IssuerService {
    pub fn new(address: ApiAddress, vault: Arc<dyn VaultTrait>, identity: Live<Identity>) -> Self {
        Self {
            address,
            vault,
            identity,
            nonces: TtlMap::new(NONCE_LIFETIME, MAX_NONCES),
        }
    }

    /// Whether `nonce` came from the Nonce Endpoint and is still good; it is spent either way.
    fn take_nonce(&self, nonce: &str) -> bool {
        self.nonces.remove(nonce).is_some()
    }
}

#[async_trait]
impl IssuerTrait for IssuerService {
    async fn build_issuance_plan(
        &self,
        role: &RolePath,
        id: &str,
        build_ctx: BuildCtx,
        requested: Vec<VcTypeConfig>,
        available_vcs: &[VcType],
    ) -> Outcome<issuance::Plan> {
        let mut vc_configs: Vec<VcTypeConfig> = Vec::new();
        let mut left_out: Vec<String> = Vec::new();
        for vc in requested {
            if !vc.is_supported() {
                left_out.push(format!("{vc} (format not supported)"));
            } else if !available_vcs.contains(vc.vc_type()) {
                left_out.push(format!("{vc} (not issued here)"));
            } else {
                vc_configs.push(vc);
            }
        }
        if vc_configs.is_empty() {
            let reason = match left_out.is_empty() {
                true => "No credential requested".to_string(),
                false => format!(
                    "None of the requested credentials can be issued: {}",
                    left_out.join(", ")
                ),
            };
            return Err(Errors::format(BadFormat::Received, reason));
        }
        if !left_out.is_empty() {
            warn!("Requested credentials left out: {}", left_out.join(", "));
        }

        let aud = self.host();
        let issuer_did = self.identity.get().did().id().to_string();

        let issuance = issuance::Plan {
            role: role.clone(),
            id: id.to_string(),
            subject_name: build_ctx.subject_name.clone(),
            vc_type_config: vc_configs,
            build_ctx,
            aud,
            issuer_did,
        };

        Ok(issuance)
    }

    fn get_cred_offer_data(&self, model: &issuance::Model) -> CredentialOffer {
        info!("Retrieving credential offer data");

        CredentialOffer::pre_authorized(self.host(), &model.pre_auth_code, &model.vc_type_config)
    }

    fn generate_issuing_uri(&self, offer_type: CredentialOfferPassing) -> Outcome<String> {
        let issuer_url = self.issuer_url();

        match offer_type {
            CredentialOfferPassing::ByReference(id) => {
                let credential_offer_endpoint =
                    format!("{issuer_url}{}?id={id}", IssuerRoutes::CREDENTIAL_OFFER);
                let encoded = urlencoding::encode(&credential_offer_endpoint);

                let uri = format!(
                    "openid-credential-offer://?credential_offer_uri={}",
                    encoded
                );
                info!("Issuing uri (by reference): {uri}");
                Ok(uri)
            }
            CredentialOfferPassing::ByValue(cred_offer) => {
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
        let host = self.host();
        let issuer_url = self.issuer_url();
        let credential = format!("{issuer_url}{}", IssuerRoutes::CREDENTIAL);
        let nonce = format!("{issuer_url}{}", IssuerRoutes::NONCE);
        IssuerMetadata::new(&host, &credential, &nonce, vcs)
    }

    fn get_oauth_server_data(&self) -> AuthServerMetadata {
        let host = self.host();
        let token = format!("{}{}", self.issuer_url(), IssuerRoutes::TOKEN);
        AuthServerMetadata::new(&host, &token)
    }

    // The code is single use (OpenID4VCI 1.0 §4.1.1): whoever calls this spends it first
    // (`IssuanceRepoTrait::spend_code`).
    fn get_token(&self, model: &issuance::Model) -> TokenResponse {
        info!("Giving token");
        TokenResponse::new(&model.token, model.token_expiration as u32)
    }

    fn new_nonce(&self) -> String {
        let nonce = create_opaque_token();
        self.nonces.insert(nonce.clone(), ());
        nonce
    }
    async fn validate_cred_req(
        &self,
        issuance: &issuance::Model,
        cred_req: CredentialRequest,
        token: &str,
    ) -> Outcome<ValidatedCredentialRequest> {
        info!("Validating credential request");

        if issuance.token != token {
            return Err(Errors::forbidden("token does not match"));
        }
        if issuance.token_expired(Utc::now()) {
            return Err(Errors::forbidden("token has expired"));
        }
        let vc_config = requested_config(issuance, &cred_req)?;

        let proof = proof_jwt(cred_req)?;
        let proof = Verifier::verify_enveloped(proof, JwtCheck::did(Some(issuance.aud.clone())))
            .await
            .map_err(|e| invalid_proof(e.reason()))?;
        validate_did_possession(&proof, |nonce| self.take_nonce(nonce))?;

        Ok(ValidatedCredentialRequest {
            holder: proof.kid()?.did().clone(),
            config: vc_config,
        })
    }

    async fn sign_claims(&self, claims: &JwtClaims<VcPayload>) -> Outcome<Jwt<VcPayload>> {
        info!("Issuing credential");

        let identity = self.identity.get();
        // The agent always signs with its identity key; the key ref only names it in the wallet.
        let key = PrivateKey::try_from(self.vault.read(&IDENTITY_PRIVATE_KEY).await?)?;
        let sig_ctx = SigningCtx::new(
            identity.did().clone(),
            key,
            identity.key_ref().fragment().to_string(),
        );

        Signer::sign_enveloped(&sig_ctx, claims)
    }
}

// ===== Internal helpers ======================================================

impl IssuerService {
    /// The issuer's host URL: its identifier (`credential_issuer`) and the `aud` of every proof.
    fn host(&self) -> String {
        self.address.hosts().url(Transport::Http)
    }

    /// `<host><api path>/issuer`, where the issuer's routes hang.
    fn issuer_url(&self) -> String {
        format!(
            "{}{}",
            self.address.base_url(Transport::Http),
            IssuerRoutes::PREFIX
        )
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

/// The proof of possession, only as a JWT in `proofs`. No batch issuance, so a single proof.
fn proof_jwt(cred_req: CredentialRequest) -> Outcome<Jwt<DidPossession>> {
    let Some(proofs) = cred_req.proofs else {
        return Err(invalid_proof("Proof missing in request"));
    };
    let jwt = match proofs.jwt.as_deref() {
        Some([jwt]) => jwt.clone(),
        Some(_) => return Err(invalid_proof("One JWT proof expected")),
        None => {
            return Err(invalid_proof(
                "Proof method does not match with requested one",
            ));
        }
    };
    Jwt::<DidPossession>::parse(&jwt).map_err(|e| invalid_proof(e.reason()))
}

fn invalid_proof(reason: impl Into<String>) -> Errors {
    Errors::credential_request(InvalidProof, reason)
}

/// OpenID4VCI 1.0 F.1: a `c_nonce` of the Nonce Endpoint echoed, `iat` present and not in the
/// future, and `iss`, if any, the wallet that signed.
fn validate_did_possession(
    proof: &Verified<Jwt<DidPossession>>,
    fresh_nonce: impl FnOnce(&str) -> bool,
) -> Outcome<()> {
    info!("Validating proof of possession");

    match proof.claims().nonce() {
        Some(nonce) if fresh_nonce(nonce) => {}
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
    ensure_active(iat).map_err(|e| invalid_proof(e.reason()))?;

    if let Some(iss) = proof.claims().iss()
        && iss != proof.kid()?.did().id()
    {
        return Err(invalid_proof("Proof iss is not the key's DID"));
    }
    Ok(())
}
