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

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::routing::get;


/// The service's OpenAPI document and a Swagger UI page over it.
pub struct OpenapiRouter {
    /// The OpenAPI document, as JSON.
    openapi: String,
}

impl OpenapiRouter {
    /// Where the document is served, relative to the mount point.
    pub const JSON: &str = "/openapi.json";
    /// Where the Swagger UI page is served, relative to the mount point.
    pub const SWAGGER: &str = "/openapi";

    pub fn new(openapi: String) -> OpenapiRouter {
        OpenapiRouter { openapi }
    }

    /// `GET /openapi.json` serves the document; `GET /openapi`, the Swagger UI page.
    pub fn router(self) -> Router {
        Router::new()
            .route(Self::JSON, get(Self::get_json))
            // Relative to the Swagger page, so it works under any mount point.
            .route(
                Self::SWAGGER,
                get(|| Self::get_swagger(Self::JSON.trim_start_matches('/'))),
            )
            .with_state(self.openapi)
    }

    async fn get_json(State(openapi): State<String>) -> impl IntoResponse {
        (
            StatusCode::OK,
            [("Content-Type", "application/json")],
            openapi.as_bytes().to_owned(),
        )
    }

    /// Swagger UI page loading the document from `route`; swagger-ui-dist is pinned to 5.36.0 and
    /// checked with Subresource Integrity, so a changed file on the CDN is not run.
    async fn get_swagger(route: &str) -> impl IntoResponse {
        let html = format!(
            r#"<!doctype html>
            <html>
            <head>
              <meta charset="utf-8" />
              <title>Swagger UI</title>
              <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5.36.0/swagger-ui.css"
                integrity="sha384-z/AtSaOHGn5MJ5auAHXUypohywlIWLBZo1jeGmhdpVIbCnFhxAH92cwdV41oyINc"
                crossorigin="anonymous" />
              <style>
                body {{ margin:0; display:flex; flex-direction:column; height:100vh; }}
                #swagger-ui {{ flex:1; }}
              </style>
            </head>
            <body>
              <div id="swagger-ui"></div>
              <script src="https://unpkg.com/swagger-ui-dist@5.36.0/swagger-ui-bundle.js"
                integrity="sha384-fUpRgC19yPykTqzdrUbdAg8NTiu16NEKf9U12J+IJWCg8/1mEI8f2+PEIz60Wyd+"
                crossorigin="anonymous"></script>
              <script>
                window.onload = function() {{
                  SwaggerUIBundle({{
                    url: "{}",
                    dom_id: '#swagger-ui',
                  }});
                }};
              </script>
            </body>
            </html>"#,
            route
        );

        Html(html)
    }
}
