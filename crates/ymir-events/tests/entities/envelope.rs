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

//! Canonical v2 envelope invariants, RFC 8785 digest integrity and attestation.

use std::sync::Arc;

use ymir_events::config::{EventNodeIdentity, EventsConfig};
use ymir_oauth::Owner;
use ymir_core::types::access::Visibility;
use crate::payloads::{VerificationAction, VerificationDirection, VerificationPayload};
use ymir_events::{
    EventAttestation, EventContext, EventEnvelope, EventPayloadTrait, EventSource,
    WebhookDeliveryFormat,
};

fn test_owner() -> Owner {
    Owner::new(
        "user-alice",
        "/admin/upm".parse().unwrap(),
        Visibility::Public,
    )
}

#[test]
fn payload_digest_is_deterministic_under_rfc8785_key_reordering() {
    let first = serde_json::json!({ "b": 2, "a": { "y": true, "x": "hello" } });
    let second = serde_json::json!({ "a": { "x": "hello", "y": true }, "b": 2 });

    let env1 = EventEnvelope::new(
        test_owner(),
        "transfers.started".parse().unwrap(),
        "test-crate",
        1,
        Some("corr-1".to_string()),
        first,
    );
    let env2 = EventEnvelope::new(
        test_owner(),
        "transfers.started".parse().unwrap(),
        "test-crate",
        1,
        Some("corr-1".to_string()),
        second.clone(),
    );

    assert_eq!(env1.spec_version, "2.0");
    assert_eq!(env1.integrity.canonicalization, "rfc8785-sha256");
    assert_eq!(env1.integrity.payload_digest, env2.integrity.payload_digest);
    assert!(env1.integrity.verify_payload(&second));

    let tampered = serde_json::json!({ "a": { "x": "tampered", "y": true }, "b": 2 });
    assert!(!env1.integrity.verify_payload(&tampered));
}

#[test]
fn apply_node_identity_fills_unset_fields_without_overwriting_remote_origin() {
    let cfg = EventsConfig {
        dataspace_id: Some("ds-prod".to_string()),
        service_name: Some("monolith".to_string()),
        instance_id: Some("node-1".to_string()),
        ..Default::default()
    };
    let identity = Arc::new(EventNodeIdentity::from_config(&cfg, "monolith"));
    identity.set_participant_id(Some("did:web:authority".to_string()));
    let snap = identity.snapshot();

    let mut local = EventEnvelope::new(
        test_owner(),
        "auth.login".parse().unwrap(),
        "auth",
        1,
        None,
        serde_json::json!({}),
    );
    local.apply_node_identity(&snap);
    assert_eq!(local.source.dataspace_id.as_deref(), Some("ds-prod"));
    assert_eq!(
        local.source.participant_id.as_deref(),
        Some("did:web:authority")
    );
    assert_eq!(local.source.service, "monolith");
    assert_eq!(local.source.instance_id, "node-1");

    let mut remote = local.clone();
    remote.source = EventSource {
        dataspace_id: Some("ds-remote".to_string()),
        participant_id: Some("did:web:worker".to_string()),
        service: "dataplane".to_string(),
        instance_id: "dp-7".to_string(),
        crate_name: "dataplane".to_string(),
    };
    remote.apply_node_identity(&snap);
    assert_eq!(remote.source.dataspace_id.as_deref(), Some("ds-remote"));
    assert_eq!(remote.source.service, "dataplane");
    assert_eq!(remote.source.instance_id, "dp-7");
}

#[test]
fn webhook_delivery_format_parses_aliases() {
    assert_eq!(
        "payload_only".parse::<WebhookDeliveryFormat>().unwrap(),
        WebhookDeliveryFormat::PayloadOnly
    );
    assert_eq!(
        "Envelope".parse::<WebhookDeliveryFormat>().unwrap(),
        WebhookDeliveryFormat::Envelope
    );
}

#[test]
fn context_attestation_populates_integrity_without_exposing_raw_material() {
    let raw_jwt = "eyJhbGciOiJFZERTQSJ9.super-secret-vp-claims.sig-bytes";
    let attestation = EventAttestation::from_material_digest(
        "jwt_vp_json",
        "did:web:holder.example",
        raw_jwt,
    );
    assert_eq!(attestation.format, "jwt_vp_json");
    assert_eq!(attestation.signer_did, "did:web:holder.example");
    assert!(attestation.signature.starts_with("sha256:"));
    assert!(!attestation.signature.contains("super-secret-vp-claims"));

    let ctx = EventContext::for_owner(test_owner()).with_attestation(attestation.clone());
    let ver = VerificationPayload {
        action: VerificationAction::Verified,
        grant_id: "grant-att-1".to_string(),
        verification_id: "ver-att-1".to_string(),
        direction: VerificationDirection::Incoming,
        holder_did: Some("did:web:holder.example".to_string()),
        verifier_did: Some("did:web:verifier.example".to_string()),
        vc_types: vec!["LegalPerson".to_string()],
        presented_vc_ids: vec!["sha256:abcd".to_string()],
        status: "Verified".to_string(),
        failure_reason: None,
    };
    let env = ver
        .into_envelope(&ctx, EventSource::for_crate("heimdall"))
        .unwrap();
    assert_eq!(env.integrity.attestation, Some(attestation));
}
