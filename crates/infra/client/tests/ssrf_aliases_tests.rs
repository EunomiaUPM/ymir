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

//! The host aliases in the anti-SSRF client: they change where it calls, and what it checks is
//! that place. In a binary of its own, because the aliases are set once per process.

use std::time::Duration;

use axum::Router;
use axum::http::Uri;
use serde_json::json;
use ymir_client::config::{HostAliases, HostAliasesConfigTrait};
use ymir_client::{ClientTrait, HttpBody, Method, ResponseExt, SsrfSafeClient, host_aliases};

const TIMEOUT: Duration = Duration::from_secs(5);

#[tokio::test]
async fn it_calls_and_checks_the_alias() {
    // A public address, that would pass as it is.
    let aliases = json!({ "agent.test": "127.0.0.1", "8.8.8.8": "127.0.0.1" });
    let aliases: HostAliases = serde_json::from_value(aliases).unwrap();
    aliases.apply_host_aliases().unwrap();

    let router = Router::new().fallback(|uri: Uri| async move { uri.to_string() });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let (private, public) = (
        SsrfSafeClient::new(true, false, TIMEOUT),
        SsrfSafeClient::new(false, false, TIMEOUT),
    );
    for host in ["agent.test", "8.8.8.8"] {
        let url = format!("http://{host}:{port}/a?b=1");
        assert_eq!(
            host_aliases().resolve(&url),
            format!("http://127.0.0.1:{port}/a?b=1")
        );

        let answer = private
            .request(Method::GET, &url, None, HttpBody::None)
            .await;
        assert_eq!(answer.unwrap().parse_text().await.unwrap(), "/a?b=1");
        assert!(private.validate_url(&url).await.is_ok());

        let refused = public
            .request(Method::GET, &url, None, HttpBody::None)
            .await;
        assert!(refused.is_err(), "{host}");
        assert!(public.validate_url(&url).await.is_err(), "{host}");
    }
}
