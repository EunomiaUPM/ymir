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

//! Credentials that are not about the holder's DID: registration numbers and labels, which a legal
//! person of the holder has to point to.

mod support;

use serde_json::{Value, json};
use support::{Party, document};
use ymir_core::errors::Outcome;
use ymir_gaiax::label::CompliantCredential;
use ymir_verifier::validations::{PresentedVc, check_bindings, verify_vc};

/// Checks what `holder` presents, credential by credential and then together.
async fn present(holder: &Party, jwts: &[&str]) -> Outcome<()> {
    let mut presented: Vec<PresentedVc> = Vec::new();
    for jwt in jwts {
        presented.push(verify_vc(jwt, &holder.did).await?);
    }
    check_bindings(&presented)
}

/// A registration number `urn:number`, of the notary.
fn number(notary: &Party) -> String {
    let subject = json!({ "id": "urn:number#cs", "gx:vatID": "ESB12345678" });
    notary.sign(document(notary, "gx:VatID", "urn:number", subject))
}

/// A legal person that `issuer` says of itself, with this registration number.
fn person(issuer: &Party, number: Value) -> String {
    let subject = json!({ "id": "urn:person#cs", "gx:registrationNumber": number });
    issuer.sign(document(issuer, "gx:LegalPerson", "urn:person", subject))
}

/// A label over the credential `jwt`.
fn label(clearing_house: &Party, jwt: &str) -> String {
    let covered = json!({
        "id": "urn:person",
        "gx:credentialType": "gx:LegalPerson",
        "digestSRI": CompliantCredential::digest_of(jwt).unwrap(),
    });
    let subject = json!({ "id": "urn:label#cs", "gx:compliantCredentials": [covered] });
    clearing_house.sign(document(
        clearing_house,
        "gx:LabelCredential",
        "urn:label",
        subject,
    ))
}

#[tokio::test]
async fn a_number_is_of_whose_legal_person_points_to_it() {
    let (notary, holder) = (Party::new(), Party::new());
    let number = number(&notary);
    let link = json!({ "id": "urn:number#cs" });
    for link in [link.clone(), json!([{ "id": "urn:other" }, link])] {
        let person = person(&holder, link);
        present(&holder, &[&number, &person]).await.unwrap();
    }
}

/// A number is public: having the credential of another does not make it yours.
#[tokio::test]
async fn a_number_that_nobody_points_to_is_refused() {
    let (notary, holder, owner) = (Party::new(), Party::new(), Party::new());
    let number = number(&notary);
    let other = person(&holder, json!({ "id": "urn:other#cs" }));
    // The legal person of its real owner does not help either.
    let owners = person(&owner, json!({ "id": "urn:number#cs" }));
    for jwts in [&[&number][..], &[&number, &other], &[&number, &owners]] {
        let jwts: Vec<&str> = jwts.iter().map(|jwt| jwt.as_str()).collect();
        assert!(present(&holder, &jwts).await.is_err());
    }
}

#[tokio::test]
async fn a_label_is_of_whose_legal_person_it_covers() {
    let (clearing_house, holder) = (Party::new(), Party::new());
    let mine = person(&holder, json!({ "id": "urn:number#cs" }));
    let good = label(&clearing_house, &mine);
    present(&holder, &[&good, &mine]).await.unwrap();

    let another = person(&holder, json!({ "id": "urn:changed#cs" }));
    assert!(present(&holder, &[&good, &another]).await.is_err());
}

/// Otherwise anyone would give itself a registration number or a label.
#[tokio::test]
async fn a_holder_only_issues_its_legal_person_and_the_terms() {
    let holder = Party::new();
    let terms = document(
        &holder,
        "gx:Issuer",
        "urn:terms",
        json!({ "id": "urn:terms#cs" }),
    );
    present(&holder, &[&holder.sign(terms)]).await.unwrap();
    let person = person(&holder, json!({ "id": "urn:number#cs" }));
    for own in [number(&holder), label(&holder, &person)] {
        assert!(present(&holder, &[&own, &person]).await.is_err());
    }
}
