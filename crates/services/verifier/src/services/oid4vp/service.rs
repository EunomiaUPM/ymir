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

use async_trait::async_trait;
use chrono::{Duration, Utc};
use ymir_core::config::address::{AddressConfigTrait, Transport};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::Live;
use ymir_crypto::Verified;
use ymir_crypto::capabilities::{Signer, Verifier};
use ymir_crypto::dids::{IDENTITY_PRIVATE_KEY, Identity};
use ymir_crypto::jwt::{Jwt, JwtCheck, JwtClaims, JwtHeaderTrait};
use ymir_crypto::keys::{PrivateKey, SigningCtx};
use ymir_http::routes::{base, fill};
use ymir_oid4vc::entities::received_verification::{Model, Plan};
use ymir_oid4vc::verification::{
    AuthorizationRequest, DECENTRALIZED_IDENTIFIER_PREFIX, DIRECT_POST, DcqlQuery,
    PresentationsByQuery, QueryAnswer, REDIRECT_URI_PREFIX, RequestObjectPayload, RequestPassing,
    RequestReference, SELF_ISSUED_AUDIENCE, VerificationStatus, client_metadata,
};
use ymir_vault::VaultTrait;
use ymir_vc::Rejection;
use ymir_vc::types::VcRequirement;
use ymir_vc::vps::{VpClaimsExt, VpPayload};

use super::VerifierConfig;
use crate::VerifierTrait;
use crate::http::VerifierRoutes;
#[cfg(feature = "gaiax")]
use crate::validations::check_bindings;
use crate::validations::{PresentedVc, validate_nonce, validate_vp_holder, verify_vc};

/// How long a served Request Object stays valid.
const REQUEST_OBJECT_TTL_SECS: i64 = 300;

/// [`VerifierTrait`] over OpenID4VP 1.0. By default the request goes by reference (§5.10): the
/// `openid4vp://` URI carries the Client Identifier (`decentralized_identifier:<did>`, §5.9.3) and
/// a `request_uri` to a Request Object signed with the agent's identity. With
/// [`RequestPassing::ByValue`] every parameter travels in the URI, unsigned, under the
/// `redirect_uri:` prefix. The answer comes by `direct_post` (§8.2).
pub struct VerifierService {
    config: VerifierConfig,
    vault: Arc<dyn VaultTrait>,
    identity: Live<Identity>,
}

impl VerifierService {
    pub fn new(
        config: VerifierConfig,
        vault: Arc<dyn VaultTrait>,
        identity: Live<Identity>,
    ) -> Self {
        Self {
            config,
            vault,
            identity,
        }
    }
}

#[async_trait]
impl VerifierTrait for VerifierService {
    /// The plan's audience is the response URI without the state, which [`Plan`]'s conversion
    /// appends: once stored, `audience` is the verification's response URI.
    fn build_vp_plan(&self, grant_id: &str, vcs: &[VcRequirement]) -> Outcome<Plan> {
        if vcs.is_empty() {
            return Err(Errors::format(
                BadFormat::Received,
                "No credential requested",
            ));
        }
        #[cfg(feature = "gaiax")]
        let vc_type = ymir_gaiax::rules::with_legal_person(vcs);
        #[cfg(not(feature = "gaiax"))]
        let vc_type = vcs.to_vec();

        Ok(Plan {
            grant_id: grant_id.to_string(),
            audience: format!("{}{}", self.verifier_url(), base(VerifierRoutes::VERIFY)),
            vc_type,
        })
    }

    async fn generate_verification_uri(&self, model: &Model) -> Outcome<String> {
        let client_id = self.client_id(model);
        match self.config.request_passing() {
            RequestPassing::ByReference => RequestReference {
                client_id,
                request_uri: format!(
                    "{}{}",
                    self.verifier_url(),
                    fill(VerifierRoutes::REQUEST, &model.state)
                ),
                post: true,
            }
            .to_uri(),
            RequestPassing::ByValue => AuthorizationRequest {
                client_id,
                response_uri: model.audience.clone(),
                nonce: model.nonce.clone(),
                state: Some(model.state.clone()),
                dcql_query: dcql_query(model),
            }
            .to_uri(),
        }
    }

    async fn request_object(&self, model: &Model, wallet_nonce: Option<String>) -> Outcome<String> {
        if self.config.request_passing() != RequestPassing::ByReference {
            return Err(Errors::format(
                BadFormat::Received,
                "This verifier passes its requests by value: there is no Request Object",
            ));
        }
        if model.status != VerificationStatus::Pending {
            return Err(Errors::forbidden(
                "The verification is no longer waiting for a presentation",
            ));
        }

        let identity = self.identity.get();
        let client_id = format!("{}{}", DECENTRALIZED_IDENTIFIER_PREFIX, identity.did().id());
        let now = Utc::now();
        let claims = JwtClaims::new(RequestObjectPayload {
            client_id: client_id.clone(),
            response_type: "vp_token".to_string(),
            response_mode: DIRECT_POST.to_string(),
            response_uri: model.audience.clone(),
            state: Some(model.state.clone()),
            dcql_query: dcql_query(model),
            client_metadata: Some(client_metadata()),
            wallet_nonce,
        })
        .with_iss(&client_id)
        .with_aud(SELF_ISSUED_AUDIENCE)
        .with_nonce(&model.nonce)
        .with_iat(now)
        .with_exp(now + Duration::seconds(REQUEST_OBJECT_TTL_SECS));

        // The agent always signs with its identity key; the key ref only names it in the wallet.
        let key = PrivateKey::try_from(self.vault.read(&IDENTITY_PRIVATE_KEY).await?)?;
        let sig_ctx = SigningCtx::new(
            identity.did().clone(),
            key,
            identity.key_ref().fragment().to_string(),
        );
        Ok(Signer::sign_enveloped(&sig_ctx, &claims)?
            .as_str()
            .to_string())
    }

    async fn verify_all(
        &self,
        model: &mut Model,
        vp_token: &str,
    ) -> Outcome<Verified<Jwt<VpPayload>>> {
        let result = self.verify_vp_token(model, vp_token).await;
        model.ended_at = Some(Utc::now());
        model.status = match &result {
            Ok(_) => VerificationStatus::Verified,
            Err(_) => VerificationStatus::Failed,
        };
        result
    }
}

impl VerifierService {
    /// `<host><api path>/verifier`.
    fn verifier_url(&self) -> String {
        format!(
            "{}{}",
            self.config.base_url(Transport::Http),
            VerifierRoutes::PREFIX
        )
    }

    /// The Client Identifier of the request for `model`, prefix included: the Verifier's DID
    /// when passed by reference, its response URI when by value. It is the `aud` of every
    /// presentation (B.1.3.1.2).
    fn client_id(&self, model: &Model) -> String {
        match self.config.request_passing() {
            RequestPassing::ByReference => format!(
                "{}{}",
                DECENTRALIZED_IDENTIFIER_PREFIX,
                self.identity.get().did().id()
            ),
            RequestPassing::ByValue => format!("{}{}", REDIRECT_URI_PREFIX, model.audience),
        }
    }

    /// The whole `vp_token`: every query it has to answer, each presentation and its credentials
    /// verified, all from the same holder. Returns the first presentation.
    async fn verify_vp_token(
        &self,
        model: &mut Model,
        vp_token: &str,
    ) -> Outcome<Verified<Jwt<VpPayload>>> {
        model.vpt = Some(vp_token.to_string());
        let client_id = self.client_id(model);
        let query = dcql_query(model);
        let token = PresentationsByQuery::parse(vp_token)?;

        let mut vps: Vec<Verified<Jwt<VpPayload>>> = Vec::new();
        let mut presented: Vec<PresentedVc> = Vec::new();
        for answer in token.answers(&query)? {
            for presentation in answer.presentations {
                let vp = self
                    .verify_presentation(model, &client_id, &answer, presentation, &mut presented)
                    .await?;
                check_same_holder(vps.first(), &vp)?;
                vps.push(vp);
            }
        }
        // Across presentations: with DCQL each credential query has its own.
        #[cfg(feature = "gaiax")]
        check_bindings(&presented)?;

        let first = vps
            .into_iter()
            .next()
            .ok_or_else(|| Errors::security("vp_token holds no presentation"))?;
        model.holder = Some(first.kid()?.did().id().to_string());
        Ok(first)
    }

    /// One presentation answering a query: signed by its holder for this Client Identifier (`aud`)
    /// and this request (`nonce`), its credentials verified, one of them of the requested type.
    async fn verify_presentation(
        &self,
        model: &mut Model,
        client_id: &str,
        answer: &QueryAnswer<'_>,
        presentation: &str,
        presented: &mut Vec<PresentedVc>,
    ) -> Outcome<Verified<Jwt<VpPayload>>> {
        let vp = Jwt::<VpPayload>::parse(presentation)?;
        let vp = Verifier::verify_enveloped(vp, JwtCheck::did(Some(client_id.to_string()))).await?;
        validate_vp_holder(&vp)?;
        validate_nonce(&vp, model)?;
        let holder = vp.kid()?.did().clone();

        let mut answers = false;
        for vc in vp.claims().vp_doc().credential_jwts()? {
            let checked = verify_vc(&vc, &holder).await?;
            answers |= answer.query.matches_types(&checked.types());
            presented.push(checked);
            model.vcs.push(vc);
        }
        if !answers {
            return Err(Rejection::CredentialMissing
                .error(format!("credential query '{}'", answer.query.id)));
        }
        Ok(vp)
    }
}

/// The DCQL query of a verification: one credential query per requested credential.
fn dcql_query(model: &Model) -> DcqlQuery {
    DcqlQuery::for_types(&model.vc_type)
}

/// Every presentation must come from the same holder: in the dataspace a participant is one DID.
fn check_same_holder(
    first: Option<&Verified<Jwt<VpPayload>>>,
    vp: &Verified<Jwt<VpPayload>>,
) -> Outcome<()> {
    if let Some(first) = first {
        if first.kid()?.did().id() != vp.kid()?.did().id() {
            return Err(Errors::security(
                "presentations come from different holders",
            ));
        }
    }
    Ok(())
}
