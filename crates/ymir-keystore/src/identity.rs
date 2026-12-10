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

//! The agent's own certificate and key, under `{api}/keystore/identity` (root only). They live
//! where the boot loads them (`VAULT_APP_CERT`, `VAULT_APP_PRIV_KEY`); a change is recorded as the
//! system parameter [`IDENTITY_KEY`], whose audit event tells the wallet to take the new key.

use std::sync::Arc;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ymir_core::errors::{AppResult, BadFormat, Errors, Outcome};
use ymir_core::types::oauth::{RoleTrait, SYSTEM_USER_ID, UserInfo};
use ymir_core::types::secrets::StringHelper;
use ymir_core::utils::expect_from_env;
use ymir_trust::CertTrust;
use ymir_crypto::PemHelper;
use ymir_crypto::keys::{Certificate, PrivateKey, oid};
use ymir_vault::{VaultService, VaultTrait};

use crate::entities::commands::{EditParameterCommand, NewParameterCommand};
use crate::entities::key::Key;
use crate::services::parameters::ParameterStore;

/// System parameter that records each change of the certificate (its fingerprint and subject).
pub const IDENTITY_KEY: &str = "/identity/certificate";
/// SHA-256 (base64url, as [`Certificate::thumbprint_sha256`]) of the example certificates that
/// come with the repos (`cert.pem.example` of ds-agent consumer and provider, and of heimdall; the
/// same files in eunomia-deployment).
pub const EXAMPLE_FINGERPRINTS: [&str; 3] = [
    "RVhGQh11gqkQL_z3B49n_KJ22Q6e4Oe7Xn95ZLSyWrw",
    "eU8GMPPpx1o5OHp2bHVGFJcfhCxK6WB9S_2ceSjbYtc",
    "GhTgjYE7oxZba_GzhF3Jcy2GUw8Lzy38PoNF1w9TOWo",
];

/// System parameter set when the root keeps the test certificate.
pub const KEEP_TEST_KEY: &str = "/identity/keep-test-certificate";

/// What `GET /identity/certificate` answers.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CertificateInfo {
    pub subject: String,
    pub issuer: String,
    pub not_before: Option<DateTime<Utc>>,
    pub not_after: Option<DateTime<Utc>>,
    /// SHA-256 of the DER, base64url.
    pub fingerprint: String,
    /// ETSI EN 319 412-1 legal person identifier (`VATES-…`), when it has one.
    pub organization_identifier: Option<String>,
    pub self_signed: bool,
    /// It is one of the example certificates that come with the repo.
    pub is_test: bool,
    /// The root chose to keep the test certificate.
    pub test_kept: bool,
    /// The trust anchor its chain reaches, when the agent checks trust.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trusted_by: Option<String>,
    /// Why its chain reaches no trust anchor, when the agent checks trust.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untrusted: Option<String>,
}

/// What `PUT /identity/certificate` takes: PEM certificate and its PEM private key.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CertificateUpload {
    pub certificate: String,
    pub private_key: String,
}

/// The certificate routes, over the boot's vault paths.
#[derive(Clone)]
pub struct IdentityStore {
    vault: Arc<VaultService>,
    params: Arc<dyn ParameterStore<Value>>,
    /// Fingerprints of the example certificates, to tell a test one.
    test_fingerprints: Arc<Vec<String>>,
    cert_path: Option<String>,
    priv_key_path: Option<String>,
    /// Checks the chain, to say whether it reaches a trust anchor; never refuses.
    trust: Option<Arc<dyn CertTrust>>,
}

impl IdentityStore {
    pub fn new(
        vault: Arc<VaultService>,
        params: Arc<dyn ParameterStore<Value>>,
        test_fingerprints: Vec<String>,
    ) -> Self {
        Self {
            vault,
            params,
            test_fingerprints: Arc::new(test_fingerprints),
            cert_path: None,
            priv_key_path: None,
            trust: None,
        }
    }

    /// Says, in [`CertificateInfo`], whether the certificate's chain reaches a trust anchor.
    pub fn with_trust(mut self, trust: Arc<dyn CertTrust>) -> Self {
        self.trust = Some(trust);
        self
    }

    /// Overrides the Vault secret paths for certificate and private key storage.
    pub fn with_vault_paths(
        mut self,
        cert_path: impl Into<String>,
        priv_key_path: impl Into<String>,
    ) -> Self {
        self.cert_path = Some(cert_path.into());
        self.priv_key_path = Some(priv_key_path.into());
        self
    }

    fn resolve_cert_path(&self) -> String {
        self.cert_path
            .clone()
            .unwrap_or_else(|| expect_from_env("VAULT_APP_CERT"))
    }

    fn resolve_priv_key_path(&self) -> String {
        self.priv_key_path
            .clone()
            .unwrap_or_else(|| expect_from_env("VAULT_APP_PRIV_KEY"))
    }

    /// Fingerprints of PEM certificates; the ones that do not parse are left out.
    pub fn fingerprints(pems: &[&str]) -> Vec<String> {
        pems.iter()
            .filter_map(|pem| Certificate::try_from_pem(pem).ok())
            .map(|cert| cert.thumbprint_sha256())
            .collect()
    }

    pub async fn info(&self, user: &UserInfo) -> Outcome<CertificateInfo> {
        user.require_root()?;
        let path = self.resolve_cert_path();
        let pem: StringHelper = self.vault.read(None, &path).await?;
        let cert = Certificate::try_from_pem(pem.data())?;
        let (not_before, not_after) = cert.validity();
        let fingerprint = cert.thumbprint_sha256();
        let test_kept = !self.params.batch(&system(), &[Key::new(KEEP_TEST_KEY)?]).await?.is_empty();
        let (trusted_by, untrusted) = match &self.trust {
            None => (None, None),
            Some(trust) => match trust.check(&Certificate::chain_from_pem(pem.data())?).await {
                Ok(decision) => match decision.require_not_revoked() {
                    Ok(()) => (Some(decision.anchor), None),
                    Err(e) => (None, Some(e.reason().to_string())),
                },
                Err(e) => (None, Some(e.reason().to_string())),
            },
        };
        Ok(CertificateInfo {
            subject: cert.subject(),
            issuer: cert.issuer(),
            not_before: DateTime::from_timestamp(not_before, 0),
            not_after: DateTime::from_timestamp(not_after, 0),
            is_test: self.test_fingerprints.contains(&fingerprint),
            fingerprint,
            organization_identifier: cert.subject_attr(oid::ORGANIZATION_IDENTIFIER),
            self_signed: cert.is_self_signed(),
            test_kept,
            trusted_by,
            untrusted,
        })
    }

    /// Checks the pair (the certificate holds this key, and is valid now), writes it where the
    /// boot put the old one and records the change, which the wallet listens for.
    pub async fn replace(
        &self,
        user: &UserInfo,
        upload: CertificateUpload,
    ) -> Outcome<CertificateInfo> {
        user.require_root()?;
        let bad = |why: &str| Errors::format(BadFormat::Received, why.to_string());
        let cert = Certificate::try_from_pem(&upload.certificate)?;
        cert.check_validity()?;
        let key_pem = PemHelper::priv_from_pem(upload.private_key.trim())?;
        let key = PrivateKey::from_safe_pem(key_pem.pem(), key_pem.kty(), key_pem.crv())?;
        if key.public_key().jwk_thumbprint()? != cert.public_key()?.jwk_thumbprint()? {
            return Err(bad("The certificate is not of this private key"));
        }

        let cert_pem = upload.certificate.trim().to_string();
        self.vault
            .write(None, &self.resolve_priv_key_path(), &key_pem)
            .await?;
        self.vault
            .write(
                None,
                &self.resolve_cert_path(),
                &StringHelper::new(cert_pem),
            )
            .await?;

        let record = json!({
            "fingerprint": cert.thumbprint_sha256(),
            "subject": cert.subject(),
            "changedAt": Utc::now(),
            "changedBy": user.id(),
        });
        self.record(IDENTITY_KEY, record, "Certificate in use")
            .await?;
        tracing::info!(subject = %cert.subject(), by = %user.id(), "Certificate replaced");
        self.info(user).await
    }

    /// The root keeps the test certificate: the console stops asking.
    pub async fn keep_test(&self, user: &UserInfo) -> Outcome<CertificateInfo> {
        user.require_root()?;
        self.record(
            KEEP_TEST_KEY,
            json!({ "keptAt": Utc::now(), "by": user.id() }),
            "Test certificate kept",
        )
        .await?;
        self.info(user).await
    }

    /// Creates or updates a system parameter (audited either way).
    async fn record(&self, key: &str, value: Value, description: &str) -> Outcome<()> {
        let key = Key::new(key)?;
        let found = self.params.batch(&system(), &[key.clone()]).await?;
        match found.into_iter().next() {
            None => {
                let cmd = NewParameterCommand {
                    key,
                    value,
                    description: Some(description.into()),
                };
                self.params.create(&system(), &cmd).await?;
            }
            Some(entry) => {
                let cmd = EditParameterCommand {
                    value,
                    expected_version: entry.metadata.version,
                    description: Some(description.into()),
                };
                self.params
                    .update(&system(), &key, &cmd, SYSTEM_USER_ID)
                    .await?;
            }
        }
        Ok(())
    }

    pub fn router(self) -> Router {
        Router::new()
            .route("/certificate", get(Self::get_cert).put(Self::put_cert))
            .route("/certificate/keep-test", post(Self::keep))
            .with_state(self)
    }

    async fn get_cert(
        State(s): State<IdentityStore>,
        user: UserInfo,
    ) -> AppResult<Json<CertificateInfo>> {
        Ok(Json(s.info(&user).await?))
    }

    async fn put_cert(
        State(s): State<IdentityStore>,
        user: UserInfo,
        Json(upload): Json<CertificateUpload>,
    ) -> AppResult<Json<CertificateInfo>> {
        Ok(Json(s.replace(&user, upload).await?))
    }

    async fn keep(
        State(s): State<IdentityStore>,
        user: UserInfo,
    ) -> AppResult<Json<CertificateInfo>> {
        Ok(Json(s.keep_test(&user).await?))
    }
}

/// The agent itself, owner of the system parameters.
fn system() -> UserInfo {
    ymir_oauth::acting_as(SYSTEM_USER_ID)
}
