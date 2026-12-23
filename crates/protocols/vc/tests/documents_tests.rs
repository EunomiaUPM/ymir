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

//! Credentials and presentations, in the two versions of the data model.

use chrono::{Duration, Utc};
use serde_json::{Value, json};
use ymir_crypto::jwt::{HasJwtType, JwtClaims, JwtType};
use ymir_vc::Rejection;
use ymir_vc::types::{VcType, W3cDataModelVersion};
use ymir_vc::vcs::{
    VcClaimsExt, VcDocument, VcDocumentBuilder, VcIssuer, VcJwtClaimsBuilder, VcPayload,
};
use ymir_vc::vps::{PresentedCredential, VpClaimsExt, VpJwtClaimsBuilder};

const NOTE: VcType = VcType::from_static("Note");
const VERSIONS: [W3cDataModelVersion; 2] = [W3cDataModelVersion::V1, W3cDataModelVersion::V2];

fn builder(version: W3cDataModelVersion, subject: Value) -> VcDocument {
    VcDocumentBuilder::new(&NOTE, version)
        .id("urn:vc")
        .issuer(VcIssuer::id_only("did:web:issuer.test"))
        .credential_subject(subject)
        .typed_subject()
        .build()
}

fn note(version: W3cDataModelVersion) -> VcDocument {
    builder(version, json!({ "id": "did:web:holder.test" }))
}

/// 1.1 puts the credential in the claim `vc`; 2.0, in the claims themselves.
#[test]
fn each_version_has_its_place_in_the_jwt() {
    for version in VERSIONS {
        let claims = VcJwtClaimsBuilder::new(version).vc(note(version)).build();
        let json = serde_json::to_value(&claims).unwrap();
        let v1 = version == W3cDataModelVersion::V1;
        assert_eq!(json.get("vc").is_some(), v1);
        assert_eq!(json.get("credentialSubject").is_some(), !v1);
        let typ = if v1 { JwtType::Jwt } else { JwtType::Vc };
        assert_eq!(claims.jwt_type(), typ);

        let read: JwtClaims<VcPayload> = serde_json::from_value(json).unwrap();
        assert_eq!(read.body().version(), version);
        assert_eq!(read.vc_doc().id(), "urn:vc");
        assert_eq!(read.vc_doc().issuer_did(), "did:web:issuer.test");
        assert_eq!(read.vc_doc().holder_did(), Some("did:web:holder.test"));
        assert_eq!(read.vc_doc().specialized_type(), Some(NOTE));
    }
}

#[test]
fn the_subject_says_its_type_unless_it_already_does() {
    let version = W3cDataModelVersion::V2;
    assert_eq!(note(version).credential_subject["type"], "Note");
    let typed = builder(version, json!({ "@type": "Other" }));
    assert!(typed.credential_subject.get("type").is_none());
}

/// VC DM 2.0 §4.7: `issuer` is a URL, or an object with more things that have to be kept.
#[test]
fn an_issuer_with_more_data_is_kept_whole() {
    let mut json = serde_json::to_value(note(W3cDataModelVersion::V2)).unwrap();
    let issuer = json!({ "id": "did:web:i.test", "name": { "@value": "I" }, "image": "x" });
    json["issuer"] = issuer.clone();
    let read: VcDocument = serde_json::from_value(json).unwrap();
    assert_eq!(read.issuer_did(), "did:web:i.test");
    assert_eq!(serde_json::to_value(&read.issuer).unwrap(), issuer);
}

#[test]
fn it_is_active_between_its_dates() {
    let (past, future) = (
        Utc::now() - Duration::hours(1),
        Utc::now() + Duration::hours(1),
    );
    for (from, until, active) in [
        (None, None, true),
        (Some(past), Some(future), true),
        (Some(future), None, false),
        (None, Some(past), false),
    ] {
        let mut document = note(W3cDataModelVersion::V2);
        (document.valid_from, document.valid_until) = (from, until);
        assert_eq!(document.is_active(), active, "{from:?} {until:?}");
    }
}

// ===== PRESENTATIONS =============================================================================

#[test]
fn a_presentation_gives_back_the_credentials_put_in_it() {
    let jwts = vec!["a.b.c".to_string(), "d.e.f".to_string()];
    for version in VERSIONS {
        let claims = VpJwtClaimsBuilder::new(version)
            .presentation("urn:vp", "did:web:holder.test", jwts.clone())
            .aud("https://verifier.test")
            .nonce("n")
            .build();
        assert_eq!(claims.vp_doc().credential_jwts().unwrap(), jwts);
        assert_eq!(claims.iss(), Some("did:web:holder.test"));
        assert!(claims.has_audience("https://verifier.test"));
        assert_eq!(claims.nonce(), Some("n"));
    }
}

/// VC-JOSE-COSE, and the media type of Gaia-X 24.07.
#[test]
fn an_enveloped_credential_is_a_jwt_in_a_data_url() {
    let enveloped = |vc_type: &str, id: &str| -> PresentedCredential {
        serde_json::from_value(json!({ "@context": "x", "type": vc_type, "id": id })).unwrap()
    };
    let right = "EnvelopedVerifiableCredential";
    for prefix in ["vc+jwt", "vc+ld+json+jwt"] {
        let url = format!("data:application/{prefix},a.b.c");
        assert_eq!(enveloped(right, &url).jwt().unwrap(), "a.b.c");
    }
    assert!(enveloped(right, "https://vc.test").jwt().is_err());
    assert!(
        enveloped("Other", "data:application/vc+jwt,a.b.c")
            .jwt()
            .is_err()
    );
}

// ===== REJECTIONS ================================================================================

/// The holder is told only what it could find out by itself.
#[test]
fn only_a_rejection_is_told_to_the_holder() {
    use ymir_core::errors::Errors;
    let revoked = Rejection::Revoked.error("credentialStatus");
    assert_eq!(Rejection::of(&revoked), Some(Rejection::Revoked));
    let public = Rejection::public_reason(&revoked);
    assert_eq!(public, Some("a credential is revoked"));
    let forged = Errors::security("Invalid signature");
    assert_eq!(Rejection::public_reason(&forged), None);
}
