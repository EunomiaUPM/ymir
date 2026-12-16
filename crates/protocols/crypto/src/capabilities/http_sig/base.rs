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

use http::HeaderMap;

use ymir_core::errors::{BadFormat, Errors, Outcome};

use super::SignedRequest;

/// The signature base: one line per covered component, then `@signature-params`.
pub(crate) fn signature_base(
    components: &[String],
    signature_params: &str,
    req: &SignedRequest,
    headers: &HeaderMap,
) -> Outcome<String> {
    let mut lines = Vec::with_capacity(components.len() + 1);
    for name in components {
        lines.push(format!(
            "\"{name}\": {}",
            component_value(name, req, headers)?
        ));
    }
    lines.push(format!("\"@signature-params\": {signature_params}"));
    Ok(lines.join("\n"))
}

/// The value of a covered component: a derived one (`@…`, RFC 9421 §2.2) or a header field.
fn component_value(name: &str, req: &SignedRequest, headers: &HeaderMap) -> Outcome<String> {
    let url = UrlParts::of(req.url)?;
    let value = match name {
        "@method" => req.method.to_uppercase(),
        "@target-uri" => req.url.to_string(),
        "@authority" => url.authority,
        "@scheme" => url.scheme,
        "@path" => url.path,
        "@query" => format!("?{}", url.query.unwrap_or_default()),
        "@request-target" => match url.query {
            Some(query) => format!("{}?{query}", url.path),
            None => url.path,
        },
        derived if derived.starts_with('@') => {
            return Err(Errors::security(format!(
                "Unsupported component `{derived}`"
            )));
        }
        field => {
            let values: Vec<&str> = headers
                .get_all(field)
                .iter()
                .map(|v| v.to_str().map(str::trim))
                .collect::<Result<_, _>>()
                .map_err(|e| {
                    Errors::format(BadFormat::Received, format!("Header `{field}` is not text"))
                        .with_source(e)
                })?;
            if values.is_empty() {
                return Err(Errors::security(format!(
                    "Signed header `{field}` is missing"
                )));
            }
            values.join(", ")
        }
    };
    Ok(value)
}

/// Scheme, authority, path and query of an absolute URL, normalized as RFC 9421 §2.2 asks.
struct UrlParts {
    scheme: String,
    authority: String,
    path: String,
    query: Option<String>,
}

impl UrlParts {
    fn of(url: &str) -> Outcome<Self> {
        let (scheme, rest) = url.split_once("://").ok_or_else(|| {
            Errors::format(
                BadFormat::Unknown,
                format!("`{url}` is not an absolute URL"),
            )
        })?;
        let scheme = scheme.to_ascii_lowercase();
        let (authority, path_query) = match rest.find(['/', '?']) {
            Some(at) => rest.split_at(at),
            None => (rest, ""),
        };
        let default_port = match scheme.as_str() {
            "https" => ":443",
            "http" => ":80",
            _ => "",
        };
        let authority = authority.to_ascii_lowercase();
        let authority = match !default_port.is_empty() && authority.ends_with(default_port) {
            true => authority[..authority.len() - default_port.len()].to_string(),
            false => authority,
        };
        let (path, query) = match path_query.split_once('?') {
            Some((path, query)) => (path, Some(query.to_string())),
            None => (path_query, None),
        };
        let path = match path.is_empty() {
            true => "/".to_string(),
            false => path.to_string(),
        };
        Ok(Self {
            scheme,
            authority,
            path,
            query,
        })
    }
}
