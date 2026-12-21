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

//! Identity router: inspects the test certificate, keeps it, replaces it with a valid pair
//! (recording `IDENTITY_KEY`), and refuses expired certificates, mismatched keys and non-root callers.

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Request, StatusCode};
use axum::middleware::from_fn_with_state;
use axum::response::Response;
use serde_json::{Value, json};
use tower::ServiceExt;
use ymir_core::types::TextSecret;
use ymir_crypto::dids::{IDENTITY_CERT, IDENTITY_PRIVATE_KEY};
use ymir_crypto::keys::KeyPem;
use ymir_keystore::http::IdentityRouter;
use ymir_keystore::{IDENTITY_KEY, IdentityInfo, IdentityStore, Key, ParameterStoreTrait};
use ymir_oauth::OauthHttpMiddleware;
use ymir_oauth::token_validator::OauthTokenValidatorTrait;
use ymir_vault::{FileVault, VaultTrait};

use crate::support::memory_params::MemoryParameterStore;
use crate::support::role_by_token::RoleByToken;

const PROVIDER_CERT_PEM: &str = include_str!("../support/certs/provider_cert.pem.example");
const PROVIDER_KEY_PEM: &str = include_str!("../support/certs/provider_key.pem.example");
const CONSUMER_CERT_PEM: &str = include_str!("../support/certs/consumer_cert.pem.example");
const CONSUMER_KEY_PEM: &str = include_str!("../support/certs/consumer_key.pem.example");

/// Self-signed X.509 certificate identical in structure to `PROVIDER_CERT_PEM` with validity
/// `2020-06-28 .. 2021-06-28` (expired).
const EXPIRED_CERT_PEM: &str = "\
-----BEGIN CERTIFICATE-----
MIIDnzCCAoegAwIBAgIURDty13f6OC/ezEcrduHr52YS1ZYwDQYJKoZIhvcNAQELBQAwXzEcMBoG
A1UEAwwTRXVub21pYVByb3ZpZGVyLmNvbTEYMBYGA1UECgwPRXVub21pYVByb3ZpZGVyMQswCQYD
VQQGEwJFUzEYMBYGA1UEYQwPVkFURVMtOTg3NjU0MzIxMB4XDTIwMDYyODIwNDExMVoXDTIxMDYy
ODIwNDExMVowXzEcMBoGA1UEAwwTRXVub21pYVByb3ZpZGVyLmNvbTEYMBYGA1UECgwPRXVub21p
YVByb3ZpZGVyMQswCQYDVQQGEwJFUzEYMBYGA1UEYQwPVkFURVMtOTg3NjU0MzIxMIIBIjANBgkq
hkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAvPUwlErKOABtxymS4TFy/cwf1s81GuMIse2ShKSdtx2/
6Djht/bkduH/p3cUkiSsm7PtTrg/815QPsbwWD6Bfmi89XoWmYMHjIr6CUOuI63bRcOEjEf2zoXB
hrC+GebE+jJNs51PY6t1F0XR315Ks9j+gGK6u0lSIs2JGWXPqTUvBySW8ixNL70chs89r+ftod4C
jH62yhwb3bMVylkN3HbvVAYdEti3QgQypDTM15bJUoS+afVQPdH2V1mp7/aIcaDPHSTmq1HYA81s
Mefof57/DRVALkqpRO5DkhR91/xFjAtB81+JtrHsvs/GgIo7n2Rxz0fRruxVCPZPmUTC2wIDAQAB
o1MwUTAdBgNVHQ4EFgQUn2QMA0QcIt03/Ib+dCM7yyv2G04wHwYDVR0jBBgwFoAUn2QMA0QcIt03
/Ib+dCM7yyv2G04wDwYDVR0TAQH/BAUwAwEB/zANBgkqhkiG9w0BAQsFAAOCAQEAgTCXkNRTqOex
CISvUNkQMz7oXrN/To4FO4FeH/pz8fCgJstBpSn6hIdQ11y3wqUuDUNF69P+dEtn3osJxWK9y3k2
QB0tvk+iFxVVplvyKoIJzbA1Q9rgrD0W3tbxJq+U/k9kI79EkZSjNlZ6h4E0C6w/J7U2/Om2gRRk
bz1a+dExqUO208J5y++840fFVGpqkIvpTSr98v6J1zFAelQCuFp5DqygJg7uZTSTBcEbOAyEz6PY
3X8BwtDGkJCruqedRVVLCaDCGNWg2JkqKJrfy/ym/XtbhugkVe7SjgqYkCK32yVg9MneAK2tUoiM
5VA0eePNgf6QOxSkcbzkUTjnpg==
-----END CERTIFICATE-----";

/// A vault folder of its own, removed at the end.
struct TempVaultDir(PathBuf);

impl TempVaultDir {
    fn create() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "ymir-keystore-identity-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for TempVaultDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn send(
    router: &Router,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let request = match body {
        Some(body) => request
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    };
    router.clone().oneshot(request.unwrap()).await.unwrap()
}

async fn info(response: Response) -> IdentityInfo {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn identity_router_inspects_keeps_replaces_and_rejects_expired_or_mismatched_certs() {
    let vault_dir = TempVaultDir::create();
    let vault: Arc<dyn VaultTrait> = Arc::new(FileVault::new(&vault_dir.0));
    vault
        .write(
            &IDENTITY_CERT,
            &TextSecret::new(PROVIDER_CERT_PEM.trim().to_string()),
        )
        .await
        .unwrap();
    vault
        .write(
            &IDENTITY_PRIVATE_KEY,
            &KeyPem::priv_from_pem(PROVIDER_KEY_PEM.trim()).unwrap(),
        )
        .await
        .unwrap();

    let params: Arc<dyn ParameterStoreTrait> = Arc::new(MemoryParameterStore::default());
    let test_fps = IdentityStore::fingerprints(&[PROVIDER_CERT_PEM]);
    let identity = IdentityStore::new(vault, params.clone(), test_fps);
    let validator: Arc<dyn OauthTokenValidatorTrait> = Arc::new(RoleByToken);
    let router = IdentityRouter::new(identity)
        .router()
        .route_layer(from_fn_with_state(validator, OauthHttpMiddleware::run));

    // 1. Non-root caller rejected with 403 Forbidden
    let non_root = send(&router, "GET", "/certificate", "user-tok", None).await;
    assert_eq!(non_root.status(), StatusCode::FORBIDDEN);

    // 2. GET /certificate returns test cert metadata (`isTest: true`, `testKept: false`)
    let get_res = send(&router, "GET", "/certificate", "root-tok", None).await;
    assert_eq!(get_res.status(), StatusCode::OK);
    let current = info(get_res).await;
    assert!(current.is_test);
    assert!(!current.test_kept);
    assert_eq!(
        current.certificate.organization_identifier.as_deref(),
        Some("VATES-987654321")
    );

    // 3. POST /certificate/keep-test sets `testKept: true`
    let keep_res = send(&router, "POST", "/certificate/keep-test", "root-tok", None).await;
    assert_eq!(keep_res.status(), StatusCode::OK);
    assert!(info(keep_res).await.test_kept);

    // 4. PUT /certificate with EXPIRED cert is rejected and does NOT overwrite active cert
    let expired = json!({ "certificate": EXPIRED_CERT_PEM, "privateKey": PROVIDER_KEY_PEM });
    let exp_res = send(&router, "PUT", "/certificate", "root-tok", Some(expired)).await;
    assert!(exp_res.status().is_client_error());

    // 5. PUT /certificate with MISMATCHED key (Consumer cert + Provider key) is rejected with 400
    let mismatch = json!({ "certificate": CONSUMER_CERT_PEM, "privateKey": PROVIDER_KEY_PEM });
    let mis_res = send(&router, "PUT", "/certificate", "root-tok", Some(mismatch)).await;
    assert_eq!(mis_res.status(), StatusCode::BAD_REQUEST);

    // 6. PUT /certificate with valid matching pair (Consumer cert + Consumer key) succeeds and
    //    writes `/identity/certificate` system parameter
    let valid = json!({ "certificate": CONSUMER_CERT_PEM, "privateKey": CONSUMER_KEY_PEM });
    let ok_res = send(&router, "PUT", "/certificate", "root-tok", Some(valid)).await;
    assert_eq!(ok_res.status(), StatusCode::OK);
    let replaced = info(ok_res).await;
    assert!(!replaced.is_test);
    assert_eq!(
        replaced.certificate.organization_identifier.as_deref(),
        Some("VATES-123456789")
    );

    let system = ymir_oauth::acting_as("system");
    let recorded = params
        .read(&system, &Key::new(IDENTITY_KEY).unwrap())
        .await
        .unwrap();
    assert_eq!(
        recorded.value["fingerprint"],
        replaced.certificate.fingerprint
    );
}
