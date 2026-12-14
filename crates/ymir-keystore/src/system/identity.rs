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

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::access::{RoleTrait, UserInfo};
use ymir_vault::TextSecret;
use ymir_trust::CertTrust;
use ymir_crypto::certs::{Certificate, oid};
use ymir_crypto::keys::PrivateKey;
use ymir_crypto::keys::KeyPem;
use ymir_vault::VaultTrait;

use crate::system::system_user;
use crate::entities::Key;
use crate::services::parameters::ParameterStoreTrait;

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
    vault: Arc<dyn VaultTrait>,
    params: Arc<dyn ParameterStoreTrait>,
    /// Fingerprints of the example certificates, to tell a test one.
    test_fingerprints: Arc<Vec<String>>,
    /// Checks the chain, to say whether it reaches a trust anchor; never refuses.
    trust: Option<Arc<dyn CertTrust>>,
}

impl IdentityStore {
    pub fn new(
        vault: Arc<dyn VaultTrait>,
        params: Arc<dyn ParameterStoreTrait>,
        test_fingerprints: Vec<String>,
    ) -> Self {
        Self { vault, params, test_fingerprints: Arc::new(test_fingerprints), trust: None }
    }

    /// Says, in [`CertificateInfo`], whether the certificate's chain reaches a trust anchor.
    pub fn with_trust(mut self, trust: Arc<dyn CertTrust>) -> Self {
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

    pub async fn info(&self, user: &UserInfo) -> Outcome<CertificateInfo> {
        user.require_root()?;
        let pem: TextSecret = self.vault.read(&self.vault.config().paths.identity.cert).await?;
        let cert = Certificate::try_from_pem(pem.text())?;
        let fingerprint = cert.thumbprint_sha256();
        let test_kept = !self.params.batch(&system_user(), &[Key::new(KEEP_TEST_KEY)?]).await?.is_empty();
        let trust = self.trust_of(pem.text()).await?;
        Ok(CertificateInfo {
            subject: cert.subject(),
            issuer: cert.issuer(),
            not_before: DateTime::from_timestamp(cert.not_before(), 0),
            not_after: DateTime::from_timestamp(cert.not_after(), 0),
            is_test: self.test_fingerprints.contains(&fingerprint),
            fingerprint,
            organization_identifier: cert.subject_attr(oid::ORGANIZATION_IDENTIFIER),
            self_signed: cert.is_self_signed(),
            test_kept,
            trusted_by: trust.trusted_by,
            untrusted: trust.untrusted,
        })
    }

    /// Checks the pair (the certificate holds this key, and is valid now), writes it where the
    /// boot put the old one and records the change, which the wallet listens for.
    pub async fn replace(&self, user: &UserInfo, upload: CertificateUpload) -> Outcome<CertificateInfo> {
        user.require_root()?;
        let bad = |why: &str| Errors::format(BadFormat::Received, why.to_string());
        let cert = Certificate::try_from_pem(&upload.certificate)?;
        cert.check_validity()?;
        let key_pem = KeyPem::priv_from_pem(upload.private_key.trim())?;
        let key = PrivateKey::from_safe_pem(key_pem.pem(), key_pem.kty(), key_pem.crv())?;
        if key.public_key().jwk_thumbprint()? != cert.public_key()?.jwk_thumbprint()? {
            return Err(bad("The certificate is not of this private key"));
        }

        let cert_pem = upload.certificate.trim().to_string();
        let paths = &self.vault.config().paths.identity;
        self.vault.write(&paths.private_key, &key_pem).await?;
        self.vault.write(&paths.cert, &TextSecret::new(cert_pem)).await?;

        let record = json!({
            "fingerprint": cert.thumbprint_sha256(),
            "subject": cert.subject(),
            "changedAt": Utc::now(),
            "changedBy": user.id(),
        });
        self.record(IDENTITY_KEY, record, "Certificate in use", user).await?;
        tracing::info!(subject = %cert.subject(), by = %user.id(), "Certificate replaced");
        self.info(user).await
    }

    /// The root keeps the test certificate: the console stops asking.
    pub async fn keep_test(&self, user: &UserInfo) -> Outcome<CertificateInfo> {
        user.require_root()?;
        let kept = json!({ "keptAt": Utc::now(), "by": user.id() });
        self.record(KEEP_TEST_KEY, kept, "Test certificate kept", user).await?;
        self.info(user).await
    }

    /// Whether the chain of `pem` reaches a trust anchor, when the agent checks trust.
    async fn trust_of(&self, pem: &str) -> Outcome<TrustNotice> {
        let Some(trust) = &self.trust else {
            return Ok(TrustNotice::default());
        };
        let notice = match trust.check(&Certificate::chain_from_pem(pem)?).await {
            Ok(decision) => match decision.require_not_revoked() {
                Ok(()) => TrustNotice { trusted_by: Some(decision.anchor), untrusted: None },
                Err(e) => TrustNotice { trusted_by: None, untrusted: Some(e.reason().to_string()) },
            },
            Err(e) => TrustNotice { trusted_by: None, untrusted: Some(e.reason().to_string()) },
        };
        Ok(notice)
    }

    /// Creates or updates a system parameter on behalf of `user` (audited either way).
    async fn record(&self, key: &str, value: Value, description: &str, user: &UserInfo) -> Outcome<()> {
        let key = Key::new(key)?;
        self.params.upsert(&system_user(), &key, value, description, user.id()).await?;
        Ok(())
    }
}

/// Whether a certificate's chain reaches a trust anchor: which one, or why not.
#[derive(Default)]
struct TrustNotice {
    trusted_by: Option<String>,
    untrusted: Option<String>,
}
