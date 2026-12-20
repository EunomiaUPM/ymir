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

//! Hosts called by another name, in one `ClientService` and in the process-wide pools.

use axum::Router;
use axum::http::Uri;
use serde_json::json;
use ymir_client::config::{HostAliases, HostAliasesConfigTrait};
use ymir_client::{
    ClientService, ClientTrait, HttpBody, Method, ResponseExt, StreamBody, http_client,
    protocol_client, stream_client,
};

/// Answers every request with its path and query; returns its port.
async fn echo_server() -> u16 {
    let app = Router::new().fallback(|uri: Uri| async move { uri.to_string() });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    port
}

/// `agents.test` does not exist: it is only reached through its alias.
fn aliases() -> HostAliases {
    serde_json::from_value(json!({ "agents.test": "127.0.0.1" })).unwrap()
}

#[tokio::test]
async fn aliased_host_is_called_by_its_alias_and_the_rest_of_the_url_stays() {
    let port = echo_server().await;
    let client = ClientService::builder().host_aliases(aliases()).build();

    let path = "/offer?next=http://agents.test/y";
    let url = format!("http://agents.test:{port}{path}");
    let res = client.post(&url, None, HttpBody::None).await.unwrap();

    assert_eq!(res.parse_text().await.unwrap(), path);
}

#[tokio::test]
async fn host_without_alias_is_called_as_it_is() {
    let port = echo_server().await;
    let client = ClientService::builder().host_aliases(aliases()).build();

    let res = client
        .get(&format!("http://127.0.0.1:{port}/a"), None)
        .await;

    assert_eq!(res.unwrap().parse_text().await.unwrap(), "/a");
}

/// The only test that sets the process-wide aliases: they are set once.
#[tokio::test]
async fn pools_take_the_aliases_set_at_boot_and_refuse_them_later() {
    let port = echo_server().await;
    let url = format!("http://agents.test:{port}/a");
    aliases().apply_host_aliases().unwrap();

    let quick = http_client().get(&url, None).await;
    let slow = protocol_client().get(&url, None).await;
    let stream = stream_client()
        .stream(Method::POST, &url, None, StreamBody::from("body"), None)
        .await;

    for res in [quick, slow, stream] {
        assert_eq!(res.unwrap().parse_text().await.unwrap(), "/a");
    }
    assert!(HostAliases::default().apply_host_aliases().is_err());
}
