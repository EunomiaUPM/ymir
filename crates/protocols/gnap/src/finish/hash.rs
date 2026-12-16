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

use ymir_core::errors::{Errors, Outcome};
use ymir_core::utils::{create_opaque_token, encode_url_safe_no_pad};
use ymir_crypto::integrity::HashAlg;

use crate::errors::GnapErrors;
use crate::grant_request::interact::HashMethod;
use crate::grant_response::ErrorCode;

/// The values the AS makes up for an interaction, with the hash the client checks at the end.
#[derive(Debug, Clone)]
pub struct InteractionSecrets {
    pub as_nonce: String,
    pub interact_ref: String,
    pub hash: String,
}

impl InteractionSecrets {
    /// Fresh `as_nonce` and `interact_ref`, and their hash; fails on a method we do not support.
    pub fn new(method: &HashMethod, client_nonce: &str, grant_endpoint: &str) -> Outcome<Self> {
        let as_nonce = create_opaque_token();
        let interact_ref = create_opaque_token();
        let hash = interaction_hash(
            method,
            client_nonce,
            &as_nonce,
            &interact_ref,
            grant_endpoint,
        )?;
        Ok(Self {
            as_nonce,
            interact_ref,
            hash,
        })
    }
}

/// Hash of an interaction (RFC 9635 §4.2.3), base64url without padding.
pub fn interaction_hash(
    method: &HashMethod,
    client_nonce: &str,
    as_nonce: &str,
    interact_ref: &str,
    grant_endpoint: &str,
) -> Outcome<String> {
    let alg = match method {
        HashMethod::Sha256 => HashAlg::Sha256,
        HashMethod::Sha384 => HashAlg::Sha384,
        HashMethod::Sha512 => HashAlg::Sha512,
        HashMethod::Other(other) => {
            return Err(Errors::gnap(
                ErrorCode::InvalidRequest,
                format!("Hash method '{other}' is not supported"),
            ));
        }
    };
    let input = format!("{client_nonce}\n{as_nonce}\n{interact_ref}\n{grant_endpoint}");
    Ok(encode_url_safe_no_pad(alg.digest(input)))
}
