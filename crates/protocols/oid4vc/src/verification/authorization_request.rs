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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use serde::{Deserialize, Serialize};
use url::Url;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::utils::get_query_param;
use ymir_crypto::Verified;
use ymir_crypto::jwt::Jwt;

use super::{DcqlQuery, RequestObjectPayload, client_metadata};

/// Client Identifier Prefix of an unsigned request, whose client is its response URI (§5.9.3).
pub const REDIRECT_URI_PREFIX: &str = "redirect_uri:";

/// Client Identifier Prefix of a Verifier named by its DID, which signs its requests (§5.9.3).
pub const DECENTRALIZED_IDENTIFIER_PREFIX: &str = "decentralized_identifier:";

/// Response mode where the wallet posts its answer to `response_uri` as a form (§8.2).
pub const DIRECT_POST: &str = "direct_post";

/// Code of the error a wallet answers when the Request Object is not authentic.
pub const UNTRUSTED_REQUEST: u32 = 4401;

/// An OpenID4VP 1.0 Authorization Request, as the wallet read it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationRequest {
    /// Full Client Identifier, prefix included: the `aud` of every presentation.
    pub client_id: String,
    /// Where the answer is posted, as the Verifier sent it.
    pub response_uri: String,
    pub nonce: String,
    /// Echoed back with the answer when present.
    pub state: Option<String>,
    pub dcql_query: DcqlQuery,
}

/// A request passed by reference (§5.10): who asks, and where its signed Request Object is.
#[derive(Debug, Clone)]
pub struct RequestReference {
    /// `decentralized_identifier:<did>`, the only prefix accepted here.
    pub client_id: String,
    pub request_uri: String,
    /// `request_uri_method=post`: fetch with a POST carrying a `wallet_nonce`.
    pub post: bool,
}

impl RequestReference {
    /// The reference in `uri`, or `None` when the request comes by value.
    pub fn parse(uri: &str) -> Outcome<Option<Self>> {
        let parsed = parse_uri(uri)?;
        let Ok(request_uri) = get_query_param(&parsed, "request_uri") else {
            return Ok(None);
        };

        let client_id = get_query_param(&parsed, "client_id")?;
        if !client_id.starts_with(DECENTRALIZED_IDENTIFIER_PREFIX) {
            return Err(Errors::not_impl(format!(
                "Signed requests from '{client_id}' are not supported, only DIDs"
            )));
        }
        let post = match get_query_param(&parsed, "request_uri_method") {
            Ok(method) if method == "post" => true,
            Ok(method) if method == "get" => false,
            Ok(method) => {
                return Err(Errors::format(
                    BadFormat::Received,
                    format!("Unknown request_uri_method '{method}'"),
                ));
            }
            Err(_) => false,
        };

        Ok(Some(Self {
            client_id,
            request_uri,
            post,
        }))
    }

    /// The `openid4vp://` URI of the reference, fetched with a POST (`request_uri_method=post`) when
    /// [`post`](Self::post).
    pub fn to_uri(&self) -> Outcome<String> {
        let mut params = vec![
            ("client_id", self.client_id.as_str()),
            ("request_uri", self.request_uri.as_str()),
        ];
        if self.post {
            params.push(("request_uri_method", "post"));
        }
        openid4vp_uri(&params)
    }

    /// The Verifier's DID, from the Client Identifier.
    pub fn did(&self) -> &str {
        self.client_id
            .strip_prefix(DECENTRALIZED_IDENTIFIER_PREFIX)
            .unwrap_or(&self.client_id)
    }
}

impl AuthorizationRequest {
    /// The request of a verified Request Object; only `vp_token` over `direct_post` is accepted.
    pub fn from_request_object(
        request: &Verified<Jwt<RequestObjectPayload>>,
        reference: &RequestReference,
    ) -> Outcome<Self> {
        let body = request.body();
        if body.client_id != reference.client_id {
            return Err(Errors::security(
                "The Request Object names another client_id than the request URI",
            ));
        }
        expect(&body.response_type, "vp_token", "response_type")?;
        expect(&body.response_mode, DIRECT_POST, "response_mode")?;
        let nonce = request
            .claims()
            .nonce()
            .ok_or_else(|| Errors::security("The Request Object lacks a nonce"))?;

        Ok(Self {
            client_id: body.client_id.clone(),
            response_uri: body.response_uri.clone(),
            nonce: nonce.to_string(),
            state: body.state.clone(),
            dcql_query: body.dcql_query.clone(),
        })
    }

    /// The `openid4vp://` URI of the request by value: `vp_token` over `direct_post`, with the
    /// Verifier's [`client_metadata`].
    pub fn to_uri(&self) -> Outcome<String> {
        let dcql_query = serde_json::to_string(&self.dcql_query)?;
        let metadata = client_metadata().to_string();
        let mut params = vec![
            ("response_type", "vp_token"),
            ("client_id", self.client_id.as_str()),
            ("response_mode", DIRECT_POST),
            ("response_uri", self.response_uri.as_str()),
            ("nonce", self.nonce.as_str()),
        ];
        if let Some(state) = &self.state {
            params.push(("state", state.as_str()));
        }
        params.push(("dcql_query", &dcql_query));
        params.push(("client_metadata", &metadata));
        openid4vp_uri(&params)
    }

    /// A request by value: only `vp_token` over `direct_post` from a `redirect_uri:` client.
    pub fn parse(uri: &str) -> Outcome<Self> {
        let parsed = parse_uri(uri)?;
        let param = |name: &str| get_query_param(&parsed, name);
        let optional = |name: &str| {
            parsed
                .query_pairs()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.into_owned())
        };

        if optional("request").is_some() {
            return Err(Errors::not_impl(
                "Signed OpenID4VP requests by value (JAR `request`) are not supported",
            ));
        }
        expect(&param("response_type")?, "vp_token", "response_type")?;
        expect(&param("response_mode")?, DIRECT_POST, "response_mode")?;

        let client_id = param("client_id")?;
        let response_uri = param("response_uri")?;
        match client_id.strip_prefix(REDIRECT_URI_PREFIX) {
            Some(target) if target == response_uri => {}
            Some(_) => {
                return Err(Errors::format(
                    BadFormat::Received,
                    "client_id must be redirect_uri: followed by the response_uri",
                ));
            }
            None => {
                return Err(Errors::not_impl(format!(
                    "Client Identifier Prefix of '{client_id}' is not supported"
                )));
            }
        }

        let dcql_query = serde_json::from_str(&param("dcql_query")?).map_err(|e| {
            Errors::format(BadFormat::Received, "dcql_query is not a valid DCQL query")
                .with_source(e)
        })?;

        Ok(Self {
            client_id,
            response_uri,
            nonce: param("nonce")?,
            state: optional("state"),
            dcql_query,
        })
    }
}

fn openid4vp_uri(params: &[(&str, &str)]) -> Outcome<String> {
    let uri = Url::parse_with_params("openid4vp://authorize", params).map_err(|e| {
        Errors::format(BadFormat::Sent, "Invalid OpenID4VP request URI").with_source(e)
    })?;
    Ok(uri.to_string())
}

fn parse_uri(uri: &str) -> Outcome<Url> {
    Url::parse(uri).map_err(|e| {
        Errors::format(BadFormat::Received, format!("Invalid request URI: {uri}")).with_source(e)
    })
}

fn expect(value: &str, wanted: &str, name: &str) -> Outcome<()> {
    if value != wanted {
        return Err(Errors::not_impl(format!(
            "{name} '{value}' is not supported, only '{wanted}'"
        )));
    }
    Ok(())
}
