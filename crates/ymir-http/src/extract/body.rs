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

use std::collections::HashMap;

use axum::extract::rejection::{FormRejection, JsonRejection};
use axum::{Form, Json};

use ymir_core::errors::{BadFormat, Errors, Outcome};

use super::Extract;

impl Extract {
    /// The JSON body, or a bad-format error.
    pub fn payload<T>(payload: Result<Json<T>, JsonRejection>) -> Outcome<T> {
        payload.map(|Json(v)| v).map_err(|e| {
            Errors::format(BadFormat::Received, "Error extracting Json payload").with_source(e)
        })
    }

    /// The form body, or a bad-format error.
    pub fn form<T>(payload: Result<Form<T>, FormRejection>) -> Outcome<T> {
        payload.map(|Form(v)| v).map_err(|e| {
            Errors::format(BadFormat::Received, "Error extracting form payload").with_source(e)
        })
    }

    /// The query parameter `key`, or a bad-format error if it is missing.
    pub fn query_param(params: &HashMap<String, String>, key: &str) -> Outcome<String> {
        params.get(key).cloned().ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                format!("Unable to retrieve '{}' from query params", key),
            )
        })
    }
}
