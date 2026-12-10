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

//! Lets the services of one deployment call each other as the system user with a shared secret.

use std::sync::Arc;

use async_trait::async_trait;
use sha2::{Digest, Sha256};

use super::OauthTokenValidatorTrait;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::oauth::UserInfo;

/// Recognises the deployment's service token as the system user (root) and hands every other
/// token to the wrapped validator.
pub struct ServiceTokenValidator {
    inner: Arc<dyn OauthTokenValidatorTrait>,
    digest: [u8; 32],
}

impl ServiceTokenValidator {
    /// Shortest secret accepted, so it cannot be guessed online.
    pub const MIN_SECRET_LEN: usize = 32;

    /// Fails when `secret` is shorter than [`Self::MIN_SECRET_LEN`].
    pub fn new(inner: Arc<dyn OauthTokenValidatorTrait>, secret: &str) -> Outcome<Self> {
        if secret.len() < Self::MIN_SECRET_LEN {
            return Err(Errors::security(format!(
                "the service token must have at least {} characters",
                Self::MIN_SECRET_LEN
            )));
        }
        Ok(Self {
            inner,
            digest: Sha256::digest(secret.as_bytes()).into(),
        })
    }

    /// `inner` behind a service token when `secret` is set and not blank; `inner` as it is otherwise.
    pub fn wrap(
        inner: Arc<dyn OauthTokenValidatorTrait>,
        secret: Option<&str>,
    ) -> Outcome<Arc<dyn OauthTokenValidatorTrait>> {
        match secret.map(str::trim).filter(|s| !s.is_empty()) {
            Some(secret) => Ok(Arc::new(Self::new(inner, secret)?)),
            None => Ok(inner),
        }
    }

    // Digests have a fixed length, so comparing them reveals nothing about the secret's length.
    fn matches(&self, token: &str) -> bool {
        let presented: [u8; 32] = Sha256::digest(token.as_bytes()).into();
        presented
            .iter()
            .zip(self.digest.iter())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
    }
}

#[async_trait]
impl OauthTokenValidatorTrait for ServiceTokenValidator {
    async fn validate_token<'a>(&self, token: Option<&'a str>) -> Outcome<UserInfo> {
        match token {
            Some(t) if self.matches(t) => Ok(UserInfo::system()),
            _ => self.inner.validate_token(token).await,
        }
    }

    fn user_header(&self) -> &str {
        self.inner.user_header()
    }
}
