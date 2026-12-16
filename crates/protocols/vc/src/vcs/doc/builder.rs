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
 * MERCHANTABISSLISSTY or FISSTNESS FOR A PARTISSCULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  ISSf not, see <https://www.gnu.org/licenses/>.
 */

use super::{VcDocument, VcEvidence, VcIssuer, VcRefreshService, VcSchema};
use crate::status::VcStatus;
use crate::types::{VcType, W3cDataModelVersion};
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::marker::PhantomData;
use ymir_core::types::OneOrMany;
use ymir_core::utils::{Missing, Present};

/// Builds a [`VcDocument`]; it does not compile without `id`, `issuer` and `credentialSubject`.
#[derive(Debug, Clone)]
pub struct VcDocumentBuilder<ID, ISS, CS> {
    pub context: Vec<Value>,
    pub id: Option<String>,
    pub r#type: Vec<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub issuer: Option<VcIssuer>,
    pub credential_subject: Option<Value>,
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_until: Option<DateTime<Utc>>,
    pub credential_status: Option<OneOrMany<VcStatus>>,
    pub credential_schema: Option<Vec<VcSchema>>,
    pub refresh_service: Option<VcRefreshService>,
    pub terms_of_use: Option<Value>,
    pub evidence: Option<Vec<VcEvidence>>,
    /// Write the credential's type into a subject without `type` or `@type`.
    pub typed_subject: bool,
    _marker: PhantomData<(ID, ISS, CS)>,
}

impl VcDocumentBuilder<Missing, Missing, Missing> {
    pub fn new(vc_type: &VcType, model: W3cDataModelVersion) -> Self {
        VcDocumentBuilder {
            context: vec![model.context().into()],
            id: None,
            r#type: vec!["VerifiableCredential".to_string(), vc_type.to_string()],
            name: None,
            description: None,
            issuer: None,
            credential_subject: None,
            valid_from: None,
            valid_until: None,
            credential_status: None,
            credential_schema: None,
            refresh_service: None,
            terms_of_use: None,
            evidence: None,
            typed_subject: false,
            _marker: PhantomData,
        }
    }
}

impl<ID, ISS, CS> VcDocumentBuilder<ID, ISS, CS> {
    pub fn id(mut self, id: impl Into<String>) -> VcDocumentBuilder<Present, ISS, CS> {
        self.id = Some(id.into());
        self.state()
    }

    pub fn issuer(mut self, issuer: VcIssuer) -> VcDocumentBuilder<ID, Present, CS> {
        self.issuer = Some(issuer);
        self.state()
    }

    pub fn credential_subject(
        mut self,
        credential_subject: Value,
    ) -> VcDocumentBuilder<ID, ISS, Present> {
        self.credential_subject = Some(credential_subject);
        self.state()
    }

    /// Adds a `@context` after the data model's: a URL or an embedded context.
    pub fn context(mut self, context: impl Into<Value>) -> Self {
        self.context.push(context.into());
        self
    }

    /// Writes the credential's type into a subject without `type` or `@type`.
    pub fn typed_subject(mut self) -> Self {
        self.typed_subject = true;
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn valid_from(mut self, valid_from: DateTime<Utc>) -> Self {
        self.valid_from = Some(valid_from);
        self
    }

    pub fn valid_until(mut self, valid_until: DateTime<Utc>) -> Self {
        self.valid_until = Some(valid_until);
        self
    }

    pub fn credential_status(mut self, credential_status: OneOrMany<VcStatus>) -> Self {
        self.credential_status = Some(credential_status);
        self
    }

    pub fn credential_schema(mut self, credential_schema: Vec<VcSchema>) -> Self {
        self.credential_schema = Some(credential_schema);
        self
    }

    pub fn refresh_service(mut self, refresh_service: VcRefreshService) -> Self {
        self.refresh_service = Some(refresh_service);
        self
    }

    pub fn terms_of_use(mut self, terms_of_use: Value) -> Self {
        self.terms_of_use = Some(terms_of_use);
        self
    }

    pub fn evidence(mut self, evidence: Vec<VcEvidence>) -> Self {
        self.evidence = Some(evidence);
        self
    }

    /// The same builder in another typestate.
    fn state<I, S, C>(self) -> VcDocumentBuilder<I, S, C> {
        VcDocumentBuilder {
            context: self.context,
            id: self.id,
            r#type: self.r#type,
            name: self.name,
            description: self.description,
            issuer: self.issuer,
            credential_subject: self.credential_subject,
            valid_from: self.valid_from,
            valid_until: self.valid_until,
            credential_status: self.credential_status,
            credential_schema: self.credential_schema,
            refresh_service: self.refresh_service,
            terms_of_use: self.terms_of_use,
            evidence: self.evidence,
            typed_subject: self.typed_subject,
            _marker: PhantomData,
        }
    }
}

impl VcDocumentBuilder<Present, Present, Present> {
    pub fn build(self) -> VcDocument {
        let mut credential_subject = self.credential_subject.unwrap();
        if self.typed_subject
            && let (Some(subject), Some(vc_type)) =
                (credential_subject.as_object_mut(), self.r#type.last())
            && !subject.contains_key("type")
            && !subject.contains_key("@type")
        {
            subject.insert("type".to_string(), Value::String(vc_type.clone()));
        }
        VcDocument {
            context: self.context,
            id: self.id.unwrap(),
            r#type: OneOrMany::Many(self.r#type),
            name: self.name,
            description: self.description,
            issuer: self.issuer.unwrap(),
            credential_subject,
            valid_from: self.valid_from,
            valid_until: self.valid_until,
            credential_status: self.credential_status,
            credential_schema: self.credential_schema,
            refresh_service: self.refresh_service,
            terms_of_use: self.terms_of_use,
            evidence: self.evidence.and_then(|e| serde_json::to_value(e).ok()),
        }
    }
}
