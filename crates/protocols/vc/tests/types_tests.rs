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

//! Types, configuration ids and requirements.

use std::collections::HashSet;

use serde_json::{Value, json};
use ymir_vc::types::{VcFormat, VcRequirement, VcType, VcTypeConfig, W3cDataModelVersion};

fn types(names: &[&str]) -> Vec<VcType> {
    names.iter().map(|n| n.parse().unwrap()).collect()
}

fn requirement(json: Value) -> VcRequirement {
    serde_json::from_value(json).unwrap()
}

#[test]
fn a_type_is_compared_without_case_and_written_as_it_came() {
    let type_of = |name: &str| name.parse::<VcType>().unwrap();
    assert_eq!(type_of("gx:VatID"), type_of("gx:vatid"));
    let set = HashSet::from([type_of("gx:VatID")]);
    assert!(set.contains(&type_of("GX:VATID")));
    assert_eq!(type_of("gx:vatid").to_string(), "gx:vatid");
}

#[test]
fn a_configuration_id_is_its_type_and_format() {
    for (id, vc_type, format) in [
        ("gx_VatID_jwt_vc_json", "gx:VatID", VcFormat::JwtVcJson),
        (
            "DataSpaceParticipant_jwt_vc_json",
            "DataSpaceParticipant",
            VcFormat::JwtVcJson,
        ),
        ("PID_dc+sd-jwt", "PID", VcFormat::SdJwtVc),
        ("PID_ldp_vc", "PID", VcFormat::LdpVc),
    ] {
        let config: VcTypeConfig = id.parse().unwrap();
        assert_eq!(config.vc_type().as_str(), vc_type);
        assert_eq!(*config.format(), format, "{id}");
        assert_eq!(
            config,
            VcTypeConfig::new(vc_type.parse().unwrap(), format),
            "{id}"
        );
    }
    // The ids of other issuers are opaque: they are written as they came.
    let other: VcTypeConfig = "university-degree".parse().unwrap();
    assert_eq!(other.to_string(), "university-degree");
    assert!(!other.is_supported());
}

/// As in the config: `A`, `[A, B]` or `one_of: [[A, B], C]`.
#[test]
fn a_requirement_is_met_by_any_of_its_options() {
    for (asked, held, met) in [
        (json!("A"), &["A"][..], true),
        (json!("A"), &["B"], false),
        (json!(["A", "B"]), &["B"], true),
        (json!(["A", "B"]), &["C"], false),
        (json!({ "one_of": [["A", "B"], "C"] }), &["A", "B"], true),
        (json!({ "one_of": [["A", "B"], "C"] }), &["C"], true),
        (json!({ "one_of": [["A", "B"], "C"] }), &["A"], false),
    ] {
        let requirement = requirement(asked.clone());
        assert_eq!(requirement.is_met_by(&types(held)), met, "{asked} {held:?}");
        assert_eq!(serde_json::to_value(&requirement).unwrap(), asked);
    }
}

#[test]
fn a_requirement_is_read_by_a_person() {
    let text = |json| requirement(json).to_string();
    assert_eq!(text(json!("A")), "A");
    assert_eq!(text(json!(["A", "B"])), "A | B");
    assert_eq!(text(json!({ "one_of": [["A", "B"], "C"] })), "A + B | C");
}

#[test]
fn the_context_says_the_data_model() {
    let v1 = "https://www.w3.org/2018/credentials/v1";
    let v2 = "https://www.w3.org/ns/credentials/v2";
    for (context, version) in [
        (json!(v1), Some(W3cDataModelVersion::V1)),
        (
            json!(["https://other.test", v2]),
            Some(W3cDataModelVersion::V2),
        ),
        (json!(["https://other.test"]), None),
        (json!({}), None),
    ] {
        let document = json!({ "@context": context });
        assert_eq!(W3cDataModelVersion::from_document(&document), version);
    }
}
