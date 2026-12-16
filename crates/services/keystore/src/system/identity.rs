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
//! at `vault.paths.identity` of the config; a change is recorded as the
//! system parameter [`IDENTITY_KEY`], whose audit event tells the wallet to take the new key.

use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ymir_core::errors::Outcome;
use ymir_core::types::TextSecret;
use ymir_core::types::access::{RoleTrait, UserInfo};
use ymir_crypto::certs::Certificate;
use ymir_crypto::dids::{IDENTITY_CERT, IDENTITY_PRIVATE_KEY};
use ymir_crypto::keys::{KeyPem, PrivateKey};
use ymir_trust::{CertTrustTrait, CertificateInfo, TrustNotice};
use ymir_vault::VaultTrait;

use crate::entities::Key;
use crate::services::parameters::ParameterStoreTrait;
use crate::system::system_user;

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

/// What `GET /identity/certificate` answers: the certificate, whether it is a test one, and
/// whether its chain reaches a trust anchor.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IdentityInfo {
    #[serde(flatten)]
    pub certificate: CertificateInfo,
    /// It is one of the example certificates that come with the repo.
    pub is_test: bool,
    /// The root chose to keep the test certificate.
    pub test_kept: bool,
    /// Said only when the agent checks trust.
    #[serde(flatten)]
    pub trust: TrustNotice,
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
    vault: Arc<dyn VaultTrait>,
    params: Arc<dyn ParameterStoreTrait>,
    /// Fingerprints of the example certificates, to tell a test one.
    test_fingerprints: Arc<Vec<String>>,
    /// Checks the chain, to say whether it reaches a trust anchor; never refuses.
    trust: Option<Arc<dyn CertTrustTrait>>,
}

impl IdentityStore {
    pub fn new(
        vault: Arc<dyn VaultTrait>,
        params: Arc<dyn ParameterStoreTrait>,
        test_fingerprints: Vec<String>,
    ) -> Self {
        Self {
            vault,
            params,
            test_fingerprints: Arc::new(test_fingerprints),
            trust: None,
        }
    }

    /// Says, in [`IdentityInfo`], whether the certificate's chain reaches a trust anchor.
    pub fn with_trust(mut self, trust: Arc<dyn CertTrustTrait>) -> Self {
        self.trust = Some(trust);
        self
    }

    /// Fingerprints of PEM certificates; the ones that do not parse are left out.
    pub fn fingerprints(pems: &[&str]) -> Vec<String> {
        pems.iter()
            .filter_map(|pem| Certificate::try_from_pem(pem).ok())
            .map(|cert| cert.thumbprint_sha256())
            .collect()
    }

    pub async fn info(&self, user: &UserInfo) -> Outcome<IdentityInfo> {
        user.require_root()?;
        let pem = self.vault.read(&IDENTITY_CERT).await?;
        let certificate = CertificateInfo::describe(&Certificate::try_from_pem(pem.text())?);
        let test_kept = !self
            .params
            .batch(&system_user(), &[Key::new(KEEP_TEST_KEY)?])
            .await?
            .is_empty();
        let trust = match &self.trust {
            Some(trust) => {
                TrustNotice::check(&**trust, &Certificate::chain_from_pem(pem.text())?).await
            }
            None => TrustNotice::default(),
        };
        Ok(IdentityInfo {
            is_test: self.test_fingerprints.contains(&certificate.fingerprint),
            certificate,
            test_kept,
            trust,
        })
    }

    /// Checks the pair (the certificate holds this key, and is valid now), writes it where the
    /// boot put the old one and records the change, which the wallet listens for.
    pub async fn replace(
        &self,
        user: &UserInfo,
        upload: CertificateUpload,
    ) -> Outcome<IdentityInfo> {
        user.require_root()?;
        let cert = Certificate::try_from_pem(&upload.certificate)?;
        let key_pem = KeyPem::priv_from_pem(upload.private_key.trim())?;
        cert.check_validity()?;
        cert.check_key(&PrivateKey::from_safe_pem(
            key_pem.pem(),
            key_pem.kty(),
            key_pem.crv(),
        )?)?;

        self.write_pair(&key_pem, upload.certificate.trim()).await?;

        let record = json!({
            "fingerprint": cert.thumbprint_sha256(),
            "subject": cert.subject(),
            "changedAt": Utc::now(),
            "changedBy": user.id(),
        });
        self.record(IDENTITY_KEY, record, "Certificate in use", user)
            .await?;
        tracing::info!(subject = %cert.subject(), by = %user.id(), "Certificate replaced");
        self.info(user).await
    }

    /// The root keeps the test certificate: the console stops asking.
    pub async fn keep_test(&self, user: &UserInfo) -> Outcome<IdentityInfo> {
        user.require_root()?;
        let kept = json!({ "keptAt": Utc::now(), "by": user.id() });
        self.record(KEEP_TEST_KEY, kept, "Test certificate kept", user)
            .await?;
        self.info(user).await
    }

    /// Writes the key, then the certificate; if the certificate fails, puts the old key back, so
    /// the vault never holds a key and a certificate that are not a pair.
    async fn write_pair(&self, key_pem: &KeyPem, cert_pem: &str) -> Outcome<()> {
        let old_key = self
            .vault
            .read_value(IDENTITY_PRIVATE_KEY.as_str())
            .await
            .ok();
        self.vault.write(&IDENTITY_PRIVATE_KEY, key_pem).await?;
        let Err(e) = self
            .vault
            .write(&IDENTITY_CERT, &TextSecret::new(cert_pem.to_string()))
            .await
        else {
            return Ok(());
        };
        if let Some(old_key) = old_key {
            if let Err(undo) = self
                .vault
                .write_value(IDENTITY_PRIVATE_KEY.as_str(), old_key)
                .await
            {
                tracing::error!(error = %undo, "Certificate not written and the old key not put back: they do not match");
            }
        }
        Err(e)
    }

    /// Creates or updates a system parameter on behalf of `user` (audited either way).
    async fn record(
        &self,
        key: &str,
        value: Value,
        description: &str,
        user: &UserInfo,
    ) -> Outcome<()> {
        let key = Key::new(key)?;
        self.params
            .upsert(&system_user(), &key, value, description, user.id())
            .await?;
        Ok(())
    }
}
