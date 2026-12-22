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

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use bytes::BytesMut;
use futures_util::StreamExt;
use http::HeaderMap;
use reqwest::Client;
use serde::de::DeserializeOwned;
use url::{Host, Url};

use super::{DnsSafetyError, SsrfSafeDnsResolver};
use crate::{ClientTrait, HttpBody, Method, Response, StreamBody, TraceContext, host_aliases};
use ymir_core::errors::{BadFormat, Errors, Outcome, PetitionFailure};

const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const DEFAULT_MAX_REDIRECTS: usize = 5;
/// What is kept of the body of a 5xx, for the error.
const MAX_ERROR_BODY_BYTES: usize = 8 * 1024;

static GLOBAL_SSRF_CLIENT: OnceLock<SsrfSafeClient> = OnceLock::new();

/// [`ClientTrait`] whose DNS answers are checked and pinned by an [`SsrfSafeDnsResolver`]. The host
/// aliases go first, so the checks are on where it really connects.
#[derive(Clone)]
pub struct SsrfSafeClient {
    client: Client,
    resolver: Arc<SsrfSafeDnsResolver>,
    allow_private_egress: bool,
}

impl SsrfSafeClient {
    /// Process-wide client: the one `configure_global` set, or a strict one (no private egress).
    pub fn global() -> &'static Self {
        GLOBAL_SSRF_CLIENT
            .get_or_init(|| SsrfSafeClient::new(false, false, DEFAULT_REQUEST_TIMEOUT))
    }

    /// Sets the private-egress policy of `global()` once, at boot; false if it was already in use.
    pub fn configure_global(allow_private_egress: bool) -> bool {
        GLOBAL_SSRF_CLIENT
            .set(SsrfSafeClient::new(
                allow_private_egress,
                false,
                DEFAULT_REQUEST_TIMEOUT,
            ))
            .is_ok()
    }

    /// Client with the given private-egress allowance, TLS verification and timeout.
    pub fn new(allow_private_egress: bool, accept_invalid_certs: bool, timeout: Duration) -> Self {
        Self::with_resolver(
            allow_private_egress,
            accept_invalid_certs,
            timeout,
            Arc::new(SsrfSafeDnsResolver::system()),
        )
    }

    /// Client backed by a custom [`SsrfSafeDnsResolver`] (deterministic tests).
    pub fn with_resolver(
        allow_private_egress: bool,
        accept_invalid_certs: bool,
        timeout: Duration,
        resolver: Arc<SsrfSafeDnsResolver>,
    ) -> Self {
        let mut builder = Client::builder()
            .tcp_nodelay(true)
            .connect_timeout(DEFAULT_CONNECT_TIMEOUT)
            .timeout(timeout)
            .danger_accept_invalid_certs(accept_invalid_certs);
        if !allow_private_egress {
            // A proxy would resolve the host again, past the pinned IPs.
            builder = builder
                .no_proxy()
                .dns_resolver(resolver.clone())
                .redirect(SsrfSafeDnsResolver::redirect_policy(DEFAULT_MAX_REDIRECTS));
        }
        Self {
            client: builder
                .build()
                .expect("Failed to build SSRF-safe HTTP client"),
            resolver,
            allow_private_egress,
        }
    }

    /// Checks `url`, with its host alias, against this client's scheme and private-egress rules.
    pub async fn validate_url(&self, url: &str) -> Result<Url, DnsSafetyError> {
        let url = &*host_aliases().resolve(url);
        let parsed = Url::parse(url).map_err(|_| DnsSafetyError::ForbiddenHost("invalid URL"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(DnsSafetyError::ForbiddenHost(
                "unsupported target URL scheme",
            ));
        }
        if parsed.host().is_none() {
            return Err(DnsSafetyError::ForbiddenHost("invalid URL"));
        }
        if self.allow_private_egress {
            return Ok(parsed);
        }
        SsrfSafeDnsResolver::validate_static_url(&parsed)?;
        if let Some(Host::Domain(domain)) = parsed.host() {
            self.resolver.resolve_domain(domain).await?;
        }
        Ok(parsed)
    }

    /// `GET` that reads at most `max_bytes` of the body, as UTF-8 text.
    pub async fn get_text_bounded(
        &self,
        url: &str,
        headers: Option<HeaderMap>,
        max_bytes: usize,
    ) -> Outcome<String> {
        let bytes = self.get_bytes_bounded(url, headers, max_bytes).await?;
        String::from_utf8(bytes)
            .map_err(|e| Errors::parse("Response body is not valid UTF-8").with_source(e))
    }

    /// `GET` that reads at most `max_bytes` of the body and parses it as JSON.
    pub async fn get_json_bounded<T: DeserializeOwned>(
        &self,
        url: &str,
        headers: Option<HeaderMap>,
        max_bytes: usize,
    ) -> Outcome<T> {
        let bytes = self.get_bytes_bounded(url, headers, max_bytes).await?;
        serde_json::from_slice(&bytes)
            .map_err(|e| Errors::parse("Failed to deserialize JSON response").with_source(e))
    }

    async fn get_bytes_bounded(
        &self,
        url: &str,
        headers: Option<HeaderMap>,
        max_bytes: usize,
    ) -> Outcome<Vec<u8>> {
        let response = self
            .request(Method::GET, url, headers, HttpBody::None)
            .await?;
        let status = response.status();
        if !status.is_success() {
            return Err(Errors::petition(
                url,
                "GET",
                PetitionFailure::HttpStatus(status),
                format!("HTTP {status}"),
            )
            .with_http_code(status));
        }
        if let Some(len) = response.content_length()
            && len > max_bytes as u64
        {
            return Err(Errors::format(
                BadFormat::Received,
                format!("response exceeds maximum allowed size of {max_bytes} bytes"),
            ));
        }
        let mut buf = BytesMut::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| {
                Errors::petition(
                    url,
                    "GET",
                    PetitionFailure::Network,
                    "Error reading response stream",
                )
                .with_source(e)
            })?;
            if buf.len().saturating_add(chunk.len()) > max_bytes {
                return Err(Errors::format(
                    BadFormat::Received,
                    format!("response exceeds maximum allowed size of {max_bytes} bytes"),
                ));
            }
            buf.extend_from_slice(&chunk);
        }
        Ok(buf.to_vec())
    }

    async fn ensure_target(&self, url: &str) -> Outcome<()> {
        let parsed = Url::parse(url)
            .map_err(|e| Errors::format(BadFormat::Received, format!("invalid URL: {e}")))?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host().is_none() {
            return Err(Errors::format(
                BadFormat::Received,
                "only absolute http and https URLs are allowed",
            ));
        }
        if !self.allow_private_egress {
            self.resolver.ensure_parsed_url(&parsed).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl ClientTrait for SsrfSafeClient {
    async fn request(
        &self,
        method: Method,
        url: &str,
        headers: Option<HeaderMap>,
        body: HttpBody,
    ) -> Outcome<Response> {
        let url = &*host_aliases().resolve(url);
        self.ensure_target(url).await?;
        let mut headers = headers.unwrap_or_default();
        TraceContext::inject(&mut headers);
        let req = self.client.request(method.clone(), url).headers(headers);
        let req = match body {
            HttpBody::Json(value) => req.json(&value),
            HttpBody::Raw(s) => req.body(s),
            HttpBody::Bytes(bytes) => req.body(bytes),
            HttpBody::Form(pairs) => {
                let encoded = serde_urlencoded::to_string(&pairs)
                    .map_err(|e| Errors::parse("Unable to encode form body").with_source(e))?;
                req.header(
                    reqwest::header::CONTENT_TYPE,
                    "application/x-www-form-urlencoded",
                )
                .body(encoded)
            }
            HttpBody::None => req,
        };
        let response = req.send().await.map_err(|e| {
            Errors::petition(
                url,
                method.as_str(),
                PetitionFailure::Network,
                e.to_string(),
            )
            .with_http_code_opt(e.status())
            .with_source(e)
        })?;
        if response.status().is_server_error() {
            let status = response.status();
            let text = error_text(response).await;
            return Err(Errors::petition(
                url,
                method.as_str(),
                PetitionFailure::HttpStatus(status),
                text,
            )
            .with_http_code(status));
        }
        Ok(response)
    }

    async fn stream(
        &self,
        method: Method,
        url: &str,
        headers: Option<HeaderMap>,
        body: StreamBody,
        timeout: Option<Duration>,
    ) -> Outcome<Response> {
        let url = &*host_aliases().resolve(url);
        self.ensure_target(url).await?;
        let mut headers = headers.unwrap_or_default();
        TraceContext::inject(&mut headers);
        let mut req = self
            .client
            .request(method.clone(), url)
            .headers(headers)
            .body(body);
        if let Some(t) = timeout {
            req = req.timeout(t);
        }
        req.send().await.map_err(|e| {
            Errors::petition(
                url,
                method.as_str(),
                PetitionFailure::Network,
                e.to_string(),
            )
            .with_http_code_opt(e.status())
            .with_source(e)
        })
    }
}

/// The start of an error response's body, up to [`MAX_ERROR_BODY_BYTES`].
async fn error_text(response: Response) -> String {
    let mut buf = BytesMut::new();
    let mut stream = response.bytes_stream();
    while buf.len() < MAX_ERROR_BODY_BYTES
        && let Some(Ok(chunk)) = stream.next().await
    {
        let room = MAX_ERROR_BODY_BYTES - buf.len();
        buf.extend_from_slice(&chunk[..chunk.len().min(room)]);
    }
    String::from_utf8_lossy(&buf).into_owned()
}
