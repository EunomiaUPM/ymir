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

//! Revocation by CRL. The certificates of `chain/` say that theirs is at `127.0.0.1:21987`.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use ymir_core::types::Live;
use ymir_crypto::certs::Certificate;
use ymir_trust::{
    AnchorEntry, CertTrustTrait, ChainValidator, RevocationChecker, RevocationStatus, TrustAnchor,
};

const ROOT: &str = include_str!("chain/root.pem");
const INTERMEDIATE: &str = include_str!("chain/intermediate.pem");
const LEAF: &str = include_str!("chain/leaf.pem");
const REVOKED: &str = include_str!("chain/revoked.pem");
const CRL: &[u8] = include_bytes!("chain/intermediate.crl");

/// What the server answers; `None`, that there is nothing.
type Served = Arc<Mutex<Option<Vec<u8>>>>;

fn cert(pem: &str) -> Certificate {
    Certificate::try_from_pem(pem).unwrap()
}

async fn serve(served: Served) {
    async fn answer(State(served): State<Served>) -> Result<Vec<u8>, StatusCode> {
        let crl = served.lock().unwrap().clone();
        crl.ok_or(StatusCode::NOT_FOUND)
    }
    let router = Router::new()
        .route("/intermediate.crl", get(answer))
        .with_state(served);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:21987").await;
    let listener = listener.expect("the port of the certificates is free");
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
}

/// Asked again: without what was kept of the answers before.
async fn status(pem: &str) -> RevocationStatus {
    let checker = RevocationChecker::default();
    checker.status(&cert(pem), &cert(INTERMEDIATE)).await
}

/// One test, because the port is fixed.
#[tokio::test]
async fn a_certificate_is_revoked_if_the_crl_of_its_issuer_says_so() {
    let served = Served::new(Mutex::new(Some(CRL.to_vec())));
    serve(served.clone()).await;
    let good = status(LEAF).await;
    assert!(matches!(good, RevocationStatus::Good { source: "crl", .. }));
    let revoked = status(REVOKED).await;
    assert!(matches!(
        revoked,
        RevocationStatus::Revoked { source: "crl", .. }
    ));

    // It is said in the decision, and whoever asked decides.
    let anchor = AnchorEntry {
        pem: ROOT.to_string(),
        provider: None,
        country: None,
        service: None,
    };
    let anchors = TrustAnchor::from_entries(vec![anchor]);
    let validator = ChainValidator::new(Live::new(anchors))
        .with_revocation(Arc::new(RevocationChecker::default()));
    let chain = [cert(REVOKED), cert(INTERMEDIATE)];
    let decision = validator.check(&chain).await.unwrap();
    assert!(decision.require_not_revoked().is_err());

    // What cannot be trusted or read is not known, never good.
    let mut forged = CRL.to_vec();
    *forged.last_mut().unwrap() ^= 1;
    for crl in [Some(forged), Some(b"not a CRL".to_vec()), None] {
        *served.lock().unwrap() = crl;
        for pem in [LEAF, REVOKED] {
            let unknown = status(pem).await;
            assert!(
                matches!(unknown, RevocationStatus::Unknown { .. }),
                "{unknown:?}"
            );
        }
    }
}

#[tokio::test]
async fn without_a_crl_nor_ocsp_it_is_not_known() {
    let status = RevocationChecker::default()
        .status(&cert(INTERMEDIATE), &cert(ROOT))
        .await;
    let RevocationStatus::Unknown { why } = status else {
        panic!("{status:?}")
    };
    assert!(why.contains("names no OCSP responder and no CRL"));
}
