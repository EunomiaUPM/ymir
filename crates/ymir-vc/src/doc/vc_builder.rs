/*
 * Copyright (C) 2026 - Universidad Politécnica de Madrid - UPM
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WISSTHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABISSLISSTY or FISSTNESS FOR A PARTISSCULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  ISSf not, see <https://www.gnu.org/licenses/>.
 */

use super::super::{GAIA_X_CONTEXT, VcIssuer, VcType, W3cDataModelVersion};
use super::{VcEvidence, VcRefreshService, VcSchema, VcStatus, VcDocument};
use ymir_core::utils::{Missing, OneOrMany, Present};
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::marker::PhantomData;

#[derive(Debug, Clone)]
pub struct VcDocumentBuilder<ID, ISS, CS> {
    pub context: Vec<String>,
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
    _marker: PhantomData<(ID, ISS, CS)>,
}

impl VcDocumentBuilder<Missing, Missing, Missing> {
    pub fn new(vc_type: &VcType, model: W3cDataModelVersion) -> Self {
        let mut context = vec![model.context().to_string()];
        if vc_type.is_gaia_x() {
            context.push(GAIA_X_CONTEXT.to_string());
        }
        VcDocumentBuilder {
            context,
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
            _marker: PhantomData,
        }
    }
}

impl<ID, ISS, CS> VcDocumentBuilder<ID, ISS, CS> {
    pub fn id(self, id: impl Into<String>) -> VcDocumentBuilder<Present, ISS, CS> {
        VcDocumentBuilder {
            context: self.context,
            id: Some(id.into()),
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
            _marker: PhantomData,
        }
    }
    pub fn issuer(self, issuer: VcIssuer) -> VcDocumentBuilder<ID, Present, CS> {
        VcDocumentBuilder {
            context: self.context,
            id: self.id,
            r#type: self.r#type,
            name: self.name,
            description: self.description,
            issuer: Some(issuer),
            credential_subject: self.credential_subject,
            valid_from: self.valid_from,
            valid_until: self.valid_until,
            credential_status: self.credential_status,
            credential_schema: self.credential_schema,
            refresh_service: self.refresh_service,
            terms_of_use: self.terms_of_use,
            evidence: self.evidence,
            _marker: PhantomData,
        }
    }

    pub fn credential_subject(
        self,
        credential_subject: Value,
    ) -> VcDocumentBuilder<ID, ISS, Present> {
        VcDocumentBuilder {
            context: self.context,
            id: self.id,
            r#type: self.r#type,
            name: self.name,
            description: self.description,
            issuer: self.issuer,
            credential_subject: Some(credential_subject),
            valid_from: self.valid_from,
            valid_until: self.valid_until,
            credential_status: self.credential_status,
            credential_schema: self.credential_schema,
            refresh_service: self.refresh_service,
            terms_of_use: self.terms_of_use,
            evidence: self.evidence,
            _marker: PhantomData,
        }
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
}

impl VcDocumentBuilder<Present, Present, Present> {
    pub fn build(self) -> VcDocument {
        let mut credential_subject = self.credential_subject.unwrap();
        // A Gaia-X subject described by value carries its type (ICAM 25.11 §5.3.3).
        if self.context.iter().any(|c| c == GAIA_X_CONTEXT)
            && let (Some(subject), Some(vc_type)) =
                (credential_subject.as_object_mut(), self.r#type.last())
            && !subject.contains_key("type")
            && !subject.contains_key("@type")
        {
            subject.insert("type".to_string(), Value::String(vc_type.clone()));
        }
        VcDocument {
            context: self.context.into_iter().map(Value::String).collect(),
            id: self.id.unwrap(),
            // r#type: self.r#type,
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
