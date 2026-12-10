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

//! What Gaia-X adds to verifying a presentation: credentials linked to the holder through a
//! legal person (registration numbers, labels) and how that link is checked.

use serde_json::Value;

use super::validators::{Binding, PresentedVc};
use ymir_core::errors::{Errors, Outcome};
use ymir_gaiax::gx_label::CompliantCredential;

// The rules on their own live in ymir-gaiax; here, what needs the verifier's types.
pub(super) use ymir_gaiax::rules::{LINKED_TYPES, SELF_ISSUED_TYPES, with_legal_person};
use ymir_gaiax::vc_types as gx;
// /// Registration numbers and labels are their own nodes, as in Gaia-X.
// pub(super) const LINKED_TYPES: [VcType; 9] = [
//     VcType::VatId,
//     VcType::CountryCompanyNumber,
//     VcType::TaxId,
//     VcType::LeiCode,
//     VcType::Eori,
//     VcType::Euid,
//     VcType::LocalRegistrationNumber,
//     VcType::GxLabel,
//     VcType::ParticipantCompliance,
// ];
//
// /// What a participant issues about itself (CD 4.0.0 PA1.1): its legal person and the Gaia-X terms.
// pub(super) const SELF_ISSUED_TYPES: [VcType; 2] = [VcType::LegalPerson, VcType::GxIssuer];
//
// /// `requirements` plus `gx:LegalPerson` when a linked type is asked for and it is not on its own.
// pub(super) fn with_legal_person(requirements: &[VcRequirement]) -> Vec<VcRequirement> {
//     let needed = requirements
//         .iter()
//         .any(|r| r.options().iter().flatten().any(|t| LINKED_TYPES.contains(t)));
//     let asked = requirements.iter().any(|r| r.single() == Some(&VcType::LegalPerson));
//     let mut all = requirements.to_vec();
//     if needed && !asked {
//         all.push(VcType::LegalPerson.into());
//     }
//     all
// }

/// Every linked credential, tied to the holder by one of the holder's legal persons: a number by
/// its `gx:registrationNumber`, a label by the digest of the legal person it lists.
pub fn check_bindings(vcs: &[PresentedVc]) -> Outcome<()> {
    let persons: Vec<&PresentedVc> = vcs
        .iter()
        .filter(|p| !matches!(p.binding, Binding::Linked(_)) && p.is(&[gx::LEGAL_PERSON]))
        .collect();
    for vc in vcs {
        let Binding::Linked(subject) = &vc.binding else {
            continue;
        };
        let tied = if vc.is(&[gx::LABEL, gx::PARTICIPANT_COMPLIANCE]) {
            // TODO: the LegalPerson has to come in the presentation; it is not fetched from an https id (plan row 44).
            let digests = listed_digests(vc);
            persons.iter().any(|lp| {
                CompliantCredential::digest_of(lp.vc.as_str()).is_ok_and(|d| digests.contains(&d))
            })
        } else {
            persons.iter().any(|lp| {
                ids(lp
                    .vc
                    .claims()
                    .vc_doc()
                    .credential_subject
                    .get("gx:registrationNumber"))
                .contains(&subject.as_str())
            })
        };
        if !tied {
            return Err(Errors::security(
                format!("Credential {subject} is not tied to the holder by a legal person"),
                None,
            ));
        }
    }
    Ok(())
}

/// The `digestSRI` of each credential a label lists.
fn listed_digests(label: &PresentedVc) -> Vec<String> {
    let subject = &label.vc.claims().vc_doc().credential_subject;
    let entries = subject
        .get("gx:compliantCredentials")
        .and_then(Value::as_array);
    entries
        .into_iter()
        .flatten()
        .filter_map(|e| e.get("digestSRI").or_else(|| e.get("gx:digestSRI")))
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// The `id`s a link holds: one object, or an array of them.
fn ids(link: Option<&Value>) -> Vec<&str> {
    fn one(v: &Value) -> Option<&str> {
        v.get("id").or_else(|| v.get("@id")).and_then(Value::as_str)
    }
    match link {
        Some(Value::Array(items)) => items.iter().filter_map(one).collect(),
        Some(v) => one(v).into_iter().collect(),
        None => Vec::new(),
    }
}
