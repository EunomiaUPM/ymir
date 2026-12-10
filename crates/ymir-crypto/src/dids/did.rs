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

use super::{DidDocument, DidType, JwkDid, VerificationMaterial, VerificationMethod, WebDid};
use ymir_core::errors::{BadFormat, Errors, Outcome};
#[cfg(feature = "client")]
use ymir_core::errors::PetitionFailure;
use ymir_core::impl_serde_via_str;
#[cfg(feature = "client")]
use ymir_core::client::ClientTrait;
use ymir_core::utils::decode_url_safe_no_pad;
#[cfg(feature = "client")]
use ymir_core::client::{ResponseExt, http_client};
use serde_json::Value;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

/// A DID of a supported method (DID Core 1.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Did {
    /// `did:jwk`: the DID carries its own key.
    Jwk(JwkDid),
    /// `did:web`: its document is fetched from a domain.
    Web(WebDid),
}

impl Did {
    /// Parses a DID, dropping any `#fragment`; other methods than `jwk` and `web` are not implemented.
    pub fn parse(did: &str) -> Outcome<Did> {
        let did = did.split_once('#').map(|(did, _)| did).unwrap_or(did);

        if let Some(rest) = did.strip_prefix("did:web:") {
            let parts: Vec<&str> = rest.split(':').collect();
            let (host, path) = match parts.as_slice() {
                [host] => (*host, None),
                [host, path @ ..] => (*host, Some(path.join("/"))),
                _ => {
                    return Err(Errors::format(
                        BadFormat::Received,
                        "Invalid DID format",
                    ));
                }
            };
            let (domain, port) = match host.split_once("%3A") {
                Some((domain, port)) => (domain.to_owned(), Some(port.to_owned())),
                None => (host.to_owned(), None),
            };
            Ok(Did::Web(WebDid::new(did, domain, path, port)))
        } else if let Some(rest) = did.strip_prefix("did:jwk:") {
            let j = JwkDid::new(did, rest.to_owned());

            Ok(Did::Jwk(j))
        } else {
            Err(Errors::not_impl(
                format!("Did format {did} not supported"),
            ))
        }
    }

    /// The whole DID, as text.
    pub fn id(&self) -> &str {
        match self {
            Did::Jwk(j) => j.id(),
            Did::Web(w) => w.id(),
        }
    }

    /// Its method.
    pub fn r#type(&self) -> DidType {
        match self {
            Did::Jwk(_) => DidType::Jwk,
            Did::Web(_) => DidType::Web,
        }
    }

    /// Its DID Document: built locally for `did:jwk`, fetched for `did:web`.
    pub async fn resolve(&self) -> Outcome<DidDocument> {
        match self {
            Did::Jwk(j) => self.resolve_jwk(j),
            #[cfg(feature = "client")]
            Did::Web(w) => Self::resolve_web(w).await,
            #[cfg(not(feature = "client"))]
            Did::Web(w) => Err(Errors::not_impl(
                format!("resolving {} needs the `client` feature of ymir-core", w.id()),
            )),
        }
    }

    /// The document of a `did:jwk`, built from the key it carries.
    fn resolve_jwk(&self, did: &JwkDid) -> Outcome<DidDocument> {
        let jwk_bytes = decode_url_safe_no_pad(did.jwk())?;

        let jwk: Value = serde_json::from_slice(&jwk_bytes).map_err(|e| {
            Errors::format(BadFormat::Received, "Invalid JWK JSON in did:jwk").with_source(e)
        })?;

        let vm_id = format!("{}#0", did.id());

        let vm = VerificationMethod {
            id: vm_id.clone(),
            controller: did.id().to_string(),
            material: VerificationMaterial::JsonWebKey {
                public_key_jwk: jwk.clone(),
            },
            expires: None,
            revoked: None,
        };

        Ok(DidDocument::from_vms(self, vec![vm]))
    }

    /// Fetches the document of a `did:web` and checks that its `id` is this DID.
    #[cfg(feature = "client")]
    async fn resolve_web(did: &WebDid) -> Outcome<DidDocument> {
        let url = did.get_web_url();

        let res = http_client().get(&url, None).await?;

        if !res.status().is_success() {
            return Err(Errors::petition(
                url,
                "GET",
                PetitionFailure::HttpStatus(res.status()),
                "did:web resolution failed",
            ).with_http_code(res.status()));
        }

        let doc: DidDocument = res.parse_json().await?;

        if *doc.get_did() != Did::Web(did.clone()) {
            return Err(Errors::format(
                BadFormat::Received,
                format!(
                    "DID Document id mismatch: expected {}, got {}",
                    did.id(),
                    doc.get_did()
                ),
            ));
        }

        Ok(doc)
    }
}

impl Display for Did {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.id())
    }
}

impl FromStr for Did {
    type Err = Errors;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Did::parse(s)
    }
}

impl_serde_via_str!(Did);
