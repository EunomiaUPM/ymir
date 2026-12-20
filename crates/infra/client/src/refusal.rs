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

use serde_json::Value;

/// Why a service refused a request, from the body of its answer: the first of `details` (ymir),
/// `error_description` (OAuth, OpenID4VC), `message` or `error`, then each entry of `errors`.
pub fn refusal_text(body: &str) -> Option<String> {
    let body = serde_json::from_str::<Value>(body).ok()?;
    let summary = ["details", "error_description", "message", "error"]
        .into_iter()
        .filter_map(|key| body.get(key))
        .find(|value| !value.is_null())
        .map(text_of);
    let errors: Vec<String> = body
        .get("errors")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(text_of)
        .collect();
    match (summary, errors.is_empty()) {
        (summary, true) => summary,
        (Some(summary), false) => Some(format!("{summary}: {}", errors.join("; "))),
        (None, false) => Some(errors.join("; ")),
    }
}

/// A string as it is; an object by its `message`, else as JSON.
fn text_of(value: &Value) -> String {
    match value.get("message").unwrap_or(value) {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}
