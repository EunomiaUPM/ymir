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

use std::sync::Arc;

use async_trait::async_trait;
use reqwest::{Response, StatusCode};
use serde::de::DeserializeOwned;
use tracing::{info, warn};
use ymir_client::{ClientTrait, HttpBody, ResponseExt, http_client, protocol_client, refusal_text};
use ymir_core::errors::{BadFormat, ErrorInfo, Errors, Outcome};
use ymir_core::types::Live;
use ymir_core::utils::json_headers;
use ymir_crypto::dids::{DidBuilder, DidService, Identity};
use ymir_crypto::dids::{IDENTITY_CERT, IDENTITY_PRIVATE_KEY};
use ymir_crypto::entities::{did, key};
#[cfg(feature = "gaiax")]
use ymir_gaiax::ComplianceRequest;
use ymir_oid4vc::issuance::CredentialOffer;
use ymir_oid4vc::verification::{ResolvedRequest, UNTRUSTED_REQUEST};
use ymir_vault::VaultTrait;
use ymir_vc::entities::vc;

use super::{FafnirConfig, FafnirRoutes};
use crate::config::{DidConfig, DidConfigTrait, WalletConfigTrait};
use crate::types::{
    DidSearch, Oid4vcUri, PresentRequest, PresentationChoice, PresentationPreview, WalletInfo,
};
use crate::{WalletErrors, WalletTrait};

/// Id in the wallet of the agent's own key (it goes in URL paths, so it is not the vault path).
const IDENTITY_KEY_ID: &str = "identity";

/// [`WalletTrait`] over the API of a fafnir wallet. Keeps the identity in use, taken again each
/// time the default DID changes.
pub struct FafnirService {
    config: FafnirConfig,
    identity: Live<Identity>,
    services: Vec<DidService>,
    /// Where the key and certificate are read again on [`WalletTrait::rebind_identity`].
    vault: Arc<dyn VaultTrait>,
}

impl FafnirService {
    /// Takes the wallet's default DID as the identity; when it has none, registers the key and
    /// certificate of the vault as the first one.
    pub async fn new(
        config: FafnirConfig,
        vault: Arc<dyn VaultTrait>,
        services: Vec<DidService>,
    ) -> Outcome<Self> {
        let base = match Self::default_did(&config).await? {
            Some(model) => model,
            None => Self::register(&config, &*vault, &services, IDENTITY_KEY_ID).await?,
        };
        let identity = Live::new(base.identity()?);
        Ok(Self {
            config,
            identity,
            services,
            vault,
        })
    }

    /// The wallet's default DID; none when it has none yet (it answers 404).
    async fn default_did(config: &FafnirConfig) -> Outcome<Option<did::Model>> {
        let url = config.wallet_endpoint(FafnirRoutes::DID_DEFAULT, &[]);
        let res = http_client().get(&url, Some(json_headers())).await?;
        if res.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        Self::parse_or_fail(res, &url, "GET").await.map(Some)
    }

    /// Registers the key and certificate of the vault as a new key and a DID over it; the first
    /// one becomes the default on its own.
    async fn register(
        config: &FafnirConfig,
        vault: &dyn VaultTrait,
        services: &[DidService],
        key_id: &str,
    ) -> Outcome<did::Model> {
        let key_data = vault.read(&IDENTITY_PRIVATE_KEY).await?;
        let cert = match vault.read(&IDENTITY_CERT).await {
            Ok(cert) => Some(cert.text().to_string()),
            Err(e) => {
                warn!("Certificate at {IDENTITY_CERT} not read, the DID goes without x5c: {e}");
                None
            }
        };

        let key_plan = key::Plan {
            id: key_id.to_string(),
            alias: "base".to_string(),
            pem: key_data.pem().to_string(),
        };
        let key_model: key::Model = Self::post(
            config,
            FafnirRoutes::KEY_NEW,
            &[],
            HttpBody::json(&key_plan)?,
        )
        .await?;

        let builder = match config.did_config() {
            DidConfig::Jwk => DidBuilder::new_jwk(key_data.pem()),
            DidConfig::Web { web_config } => DidBuilder::new_web(
                &web_config.domain,
                web_config.path.as_deref(),
                web_config.port.as_deref(),
            ),
            DidConfig::Other(did) => {
                return Err(Errors::not_impl(format!("did type {did} not supported")));
            }
        };
        let did_plan = did::Plan {
            alias: "base".to_string(),
            builder,
            keys: vec![key_model.id],
            service: (!services.is_empty()).then(|| services.to_vec()),
            cert,
        };
        Self::post(
            config,
            FafnirRoutes::DID_NEW,
            &[],
            HttpBody::json(&did_plan)?,
        )
        .await
    }
}

#[async_trait]
impl WalletTrait for FafnirService {
    // ===== IDENTITY ==============================================================================

    async fn rebind_identity(&self) -> Outcome<()> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        let key_id = format!("{IDENTITY_KEY_ID}-{stamp}");
        let model = Self::register(&self.config, &*self.vault, &self.services, &key_id).await?;
        let model = self.set_default_did(DidSearch::Id(model.id)).await?;
        info!(did = %model.did, "Wallet identity rebound to the new key and certificate");
        Ok(())
    }

    async fn link(&self) -> Outcome<()> {
        let default = self.retrieve_default_did().await?;
        self.replace_identity_from(&default).await
    }

    async fn get_wallet(&self) -> Outcome<WalletInfo> {
        Ok(WalletInfo {
            url: self.config.wallet_api_url(),
            did: self.identity.get().did().id().to_string(),
            dids: self.retrieve_all_dids().await?,
        })
    }

    fn get_identity(&self) -> Live<Identity> {
        self.identity.clone()
    }

    // ===== READ ==================================================================================

    async fn retrieve_did(&self, search: DidSearch) -> Outcome<did::Model> {
        let id = self.resolve_to_id(&search).await?;
        Self::fetch(&self.config, FafnirRoutes::DID_BY_ID, &[&id]).await
    }

    async fn retrieve_default_did(&self) -> Outcome<did::Model> {
        Self::fetch(&self.config, FafnirRoutes::DID_DEFAULT, &[]).await
    }

    async fn retrieve_all_dids(&self) -> Outcome<Vec<did::Model>> {
        Self::fetch(&self.config, FafnirRoutes::DIDS, &[]).await
    }

    async fn retrieve_key(&self, id: &str) -> Outcome<key::Model> {
        Self::fetch(&self.config, FafnirRoutes::KEY_BY_ID, &[id]).await
    }

    async fn retrieve_all_keys(&self) -> Outcome<Vec<key::Model>> {
        Self::fetch(&self.config, FafnirRoutes::KEYS, &[]).await
    }

    async fn retrieve_vc(&self, id: &str) -> Outcome<vc::Model> {
        Self::fetch(&self.config, FafnirRoutes::VC_BY_ID, &[id]).await
    }

    async fn retrieve_all_vcs(&self) -> Outcome<Vec<vc::Model>> {
        Self::fetch(&self.config, FafnirRoutes::VCS, &[]).await
    }

    // ===== WRITE =================================================================================

    async fn register_key(&self, plan: key::Plan) -> Outcome<key::Model> {
        Self::post(
            &self.config,
            FafnirRoutes::KEY_NEW,
            &[],
            HttpBody::json(&plan)?,
        )
        .await
    }

    async fn register_did(&self, mut plan: did::Plan) -> Outcome<did::Model> {
        if plan.service.is_none() && !self.services.is_empty() {
            plan.service = Some(self.services.clone());
        }
        let model = Self::post(
            &self.config,
            FafnirRoutes::DID_NEW,
            &[],
            HttpBody::json(&plan)?,
        )
        .await?;
        self.maybe_update_identity(&model).await?;
        Ok(model)
    }

    async fn store_vc(&self, plan: vc::Plan) -> Outcome<vc::Model> {
        Self::post(
            &self.config,
            FafnirRoutes::VC_STORE,
            &[],
            HttpBody::json(&plan)?,
        )
        .await
    }

    async fn set_default_did(&self, search: DidSearch) -> Outcome<did::Model> {
        let id = self.resolve_to_id(&search).await?;
        let model = Self::post(
            &self.config,
            FafnirRoutes::DID_SET_DEFAULT,
            &[&id],
            HttpBody::None,
        )
        .await?;
        self.maybe_update_identity(&model).await?;
        Ok(model)
    }

    async fn add_key_to_did(&self, search: DidSearch, key_id: String) -> Outcome<did::Model> {
        let id = self.resolve_to_id(&search).await?;
        let model = Self::post(
            &self.config,
            FafnirRoutes::DID_KEY,
            &[&id, &key_id],
            HttpBody::None,
        )
        .await?;
        self.maybe_update_identity(&model).await?;
        Ok(model)
    }

    async fn remove_key_from_did(&self, search: DidSearch, key_id: String) -> Outcome<did::Model> {
        let id = self.resolve_to_id(&search).await?;
        let url = self
            .config
            .wallet_endpoint(FafnirRoutes::DID_KEY, &[&id, &key_id]);
        let res = http_client()
            .delete(&url, Some(json_headers()), HttpBody::None)
            .await?;
        let model = Self::parse_or_fail(res, &url, "DELETE").await?;
        self.maybe_update_identity(&model).await?;
        Ok(model)
    }

    async fn set_default_key(&self, search: DidSearch, key_id: String) -> Outcome<did::Model> {
        let id = self.resolve_to_id(&search).await?;
        let model = Self::post(
            &self.config,
            FafnirRoutes::DID_DEFAULT_KEY,
            &[&id, &key_id],
            HttpBody::None,
        )
        .await?;
        self.maybe_update_identity(&model).await?;
        Ok(model)
    }

    // ===== DELETE ================================================================================

    async fn delete_key(&self, id: &str) -> Outcome<()> {
        self.delete(FafnirRoutes::KEY_BY_ID, &[id]).await
    }

    async fn delete_did(&self, search: DidSearch) -> Outcome<()> {
        let id = self.resolve_to_id(&search).await?;
        let target: did::Model = Self::fetch(&self.config, FafnirRoutes::DID_BY_ID, &[&id]).await?;
        if self.identity.get().did().id() == target.did {
            return Err(Errors::format(
                BadFormat::Received,
                "Refusing to delete the active identity's DID. Switch the default first.",
            ));
        }
        self.delete(FafnirRoutes::DID_BY_ID, &[&id]).await
    }

    async fn delete_vc(&self, id: &str) -> Outcome<()> {
        self.delete(FafnirRoutes::VC_BY_ID, &[id]).await
    }

    // ===== OID4VCI ===============================================================================

    async fn resolve_oid4vci(&self, uri: &str) -> Outcome<CredentialOffer> {
        info!(uri, "Wallet reads an OID4VCI offer");
        let url = self
            .config
            .wallet_endpoint(FafnirRoutes::VCI_RESOLVE_OFFER, &[]);
        let res = Self::post_uri(&url, uri).await?;
        Self::parse_or_fail(res, &url, "POST").await
    }

    async fn accept_oid4vci(&self, offer: &CredentialOffer) -> Outcome<()> {
        let url = self
            .config
            .wallet_endpoint(FafnirRoutes::VCI_ACCEPT_OFFER, &[]);
        let res = protocol_client()
            .post(&url, Some(json_headers()), HttpBody::json(offer)?)
            .await?;
        Self::check_or_fail(res, &url, "POST").await
    }

    // ===== OID4VP ================================================================================

    async fn resolve_oid4vp(&self, uri: &str) -> Outcome<ResolvedRequest> {
        let url = self
            .config
            .wallet_endpoint(FafnirRoutes::VP_RESOLVE_REQUEST, &[]);
        let res = Self::post_uri(&url, uri).await?;
        if res.status().is_success() {
            return res.parse_json().await;
        }
        let status = res.status();
        let body = res.parse_text().await?;
        let info: Option<ErrorInfo> = serde_json::from_str(&body).ok();
        if info.is_some_and(|i| i.reasons.iter().any(|r| r.code == UNTRUSTED_REQUEST)) {
            return Err(Errors::security("The OID4VP request is not authentic"));
        }
        let reason = refusal_text(&body).unwrap_or_else(|| "unexpected http status".to_string());
        Err(Errors::wallet(&url, "POST", reason).with_http_code(status))
    }

    async fn preview_oid4vp(&self, uri: &str) -> Outcome<PresentationPreview> {
        let url = self.config.wallet_endpoint(FafnirRoutes::VP_PREVIEW, &[]);
        let res = Self::post_uri(&url, uri).await?;
        Self::parse_or_fail(res, &url, "POST").await
    }

    async fn present_oid4vp(
        &self,
        uri: &str,
        choice: Option<PresentationChoice>,
    ) -> Outcome<Option<String>> {
        info!(uri, "Wallet answers an OID4VP request");
        let url = self.config.wallet_endpoint(FafnirRoutes::VP_PRESENT, &[]);
        let body = HttpBody::json(&PresentRequest {
            uri: uri.to_string(),
            choice,
        })?;
        let res = protocol_client()
            .post(&url, Some(json_headers()), body)
            .await?;
        Self::redirect_or_fail(res, &url, "POST").await
    }

    async fn refuse_oid4vp(&self, uri: &str) -> Outcome<()> {
        let url = self.config.wallet_endpoint(FafnirRoutes::VP_REFUSE, &[]);
        let res = Self::post_uri(&url, uri).await?;
        Self::check_or_fail(res, &url, "POST").await
    }

    // ===== GAIA-X ================================================================================

    #[cfg(feature = "gaiax")]
    async fn request_compliance(&self, request: &ComplianceRequest) -> Outcome<vc::Model> {
        info!(url = %request.url, "Wallet asks for a compliance credential");
        let url = self
            .config
            .wallet_endpoint(FafnirRoutes::COMPLIANCE_REQUEST, &[]);
        let res = protocol_client()
            .post(&url, Some(json_headers()), HttpBody::json(request)?)
            .await?;
        Self::parse_or_fail(res, &url, "POST").await
    }
}

impl FafnirService {
    async fn fetch<T: DeserializeOwned>(
        config: &FafnirConfig,
        route: &str,
        params: &[&str],
    ) -> Outcome<T> {
        let url = config.wallet_endpoint(route, params);
        let res = http_client().get(&url, Some(json_headers())).await?;
        Self::parse_or_fail(res, &url, "GET").await
    }

    async fn post<T: DeserializeOwned>(
        config: &FafnirConfig,
        route: &str,
        params: &[&str],
        body: HttpBody,
    ) -> Outcome<T> {
        let url = config.wallet_endpoint(route, params);
        let res = http_client().post(&url, Some(json_headers()), body).await?;
        Self::parse_or_fail(res, &url, "POST").await
    }

    async fn delete(&self, route: &str, params: &[&str]) -> Outcome<()> {
        let url = self.config.wallet_endpoint(route, params);
        let res = http_client()
            .delete(&url, Some(json_headers()), HttpBody::None)
            .await?;
        Self::check_or_fail(res, &url, "DELETE").await
    }

    /// Sends an [`Oid4vcUri`] to a protocol endpoint (they wait on the other party).
    async fn post_uri(url: &str, uri: &str) -> Outcome<Response> {
        let body = HttpBody::json(&Oid4vcUri {
            uri: uri.to_string(),
        })?;
        protocol_client()
            .post(url, Some(json_headers()), body)
            .await
    }

    async fn parse_or_fail<T: DeserializeOwned>(
        res: Response,
        url: &str,
        method: &str,
    ) -> Outcome<T> {
        if !res.status().is_success() {
            return Err(Self::wallet_error(res, url, method).await);
        }
        res.parse_json().await
    }

    /// The `redirect_uri` the wallet passes on (a JSON string), or none.
    async fn redirect_or_fail(res: Response, url: &str, method: &str) -> Outcome<Option<String>> {
        if !res.status().is_success() {
            return Err(Self::wallet_error(res, url, method).await);
        }
        let body = res.parse_text().await.unwrap_or_default();
        Ok(serde_json::from_str::<String>(&body).ok())
    }

    async fn check_or_fail(res: Response, url: &str, method: &str) -> Outcome<()> {
        if !res.status().is_success() {
            return Err(Self::wallet_error(res, url, method).await);
        }
        Ok(())
    }

    /// The error of a non-2xx answer, with the wallet's reason when it gave one.
    async fn wallet_error(res: Response, url: &str, method: &str) -> Errors {
        let status = res.status();
        let reason = res
            .refusal()
            .await
            .unwrap_or_else(|| "unexpected http status".to_string());
        Errors::wallet(url, method, reason).with_http_code(status)
    }

    /// The wallet's id for `search`; a DID is looked up among the stored ones.
    async fn resolve_to_id(&self, search: &DidSearch) -> Outcome<String> {
        match search {
            DidSearch::Id(id) => Ok(id.clone()),
            DidSearch::Did(did) => self
                .retrieve_all_dids()
                .await?
                .into_iter()
                .find(|d| d.did == *did)
                .map(|d| d.id)
                .ok_or_else(|| Errors::missing_resource(did, "DID not stored in wallet")),
        }
    }

    /// Takes `model` as the identity if it is the default DID.
    async fn maybe_update_identity(&self, model: &did::Model) -> Outcome<()> {
        if model.r#default {
            self.replace_identity_from(model).await?;
        }
        Ok(())
    }

    async fn replace_identity_from(&self, model: &did::Model) -> Outcome<()> {
        self.identity.set(model.identity()?);
        Ok(())
    }
}
