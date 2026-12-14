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

//! Helpers for route templates. Each crate keeps the routes of its own routers, relative to where
//! they are mounted (`ymir_verifier::http::VerifierRoutes`, `ymir_wallet_client::http::WalletRoutes`,
//! `OpenapiRouter::JSON`).
//! Paths with a parameter are axum templates (`/pd/{state}`): routers use them as they are, and
//! whoever builds a URL fills them with [`fill`], or takes the part before the parameter with
//! [`base`]. [`mount`] puts a router under a prefix.

use axum::Router;

/// `template` with its parameter (the first `{…}` segment) replaced by `value`; unchanged if it
/// has none.
pub fn fill(template: &str, value: &str) -> String {
    match (template.find('{'), template.find('}')) {
        (Some(open), Some(close)) if open < close => {
            format!("{}{}{}", &template[..open], value, &template[close + 1..])
        }
        _ => template.to_string(),
    }
}

/// `sub` nested under `path`, or merged when `path` is empty (axum cannot nest at `/`).
pub fn mount(router: Router, path: &str, sub: Router) -> Router {
    if path.is_empty() {
        router.merge(sub)
    } else {
        router.nest(path, sub)
    }
}

/// The part of `template` before its parameter, without the trailing `/`
/// (`/verify/{state}` → `/verify`); the whole template if it has none.
pub fn base(template: &str) -> &str {
    match template.find('{') {
        Some(open) => template[..open].trim_end_matches('/'),
        None => template,
    }
}
