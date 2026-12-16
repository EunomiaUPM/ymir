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
use super::{KeySource, PublicKey};
use crate::certs::Certificate;
#[cfg(feature = "sea-orm")]
use sea_orm::FromJsonQueryResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ymir_core::errors::Outcome;

/// A [`KeySource`] as received or stored, not yet parsed: the certificate PEM or the JWK.
/// Written as `{"cert": …}` or `{"jwk": …}`; the old `Cert`/`PublicKey` names are still read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "sea-orm", derive(FromJsonQueryResult))]
pub enum KeyMaterial {
    #[serde(rename = "cert", alias = "Cert")]
    Cert(String),
    #[serde(rename = "jwk", alias = "PublicKey")]
    PublicKey(Value),
}

impl KeyMaterial {
    /// Parses the certificate or the JWK.
    pub fn key_source(&self) -> Outcome<KeySource> {
        match self {
            KeyMaterial::Cert(pem) => Ok(KeySource::Cert(Certificate::try_from_pem(pem)?)),
            KeyMaterial::PublicKey(jwk) => {
                Ok(KeySource::PublicKey(PublicKey::parse_from_jwk(jwk)?))
            }
        }
    }

    pub fn cert_pem(&self) -> Option<&str> {
        match self {
            KeyMaterial::Cert(pem) => Some(pem),
            KeyMaterial::PublicKey(_) => None,
        }
    }

    pub fn jwk(&self) -> Option<&Value> {
        match self {
            KeyMaterial::PublicKey(jwk) => Some(jwk),
            KeyMaterial::Cert(_) => None,
        }
    }
}
