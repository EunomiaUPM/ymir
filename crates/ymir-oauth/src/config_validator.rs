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

use std::sync::Arc;

use ymir_config::types::OauthConfig;
use tracing::warn;

use ymir_core::errors::{Errors, Outcome};

use crate::token_validator::{
    FixedUserValidator, OauthTokenValidatorTrait, ProxiedTokenValidator, VerifiedTokenValidator,
};

/// Builds the token validator an [`OauthConfig`] describes (here and not in ymir-config, which
/// sits below oauth).
pub trait OauthConfigValidator {
    /// The validator for this block. Fails with `strict` and no issuer, and with `built_in`, not
    /// operational; `static` in production only warns (anyone gets in as its fixed user).
    fn validator(&self, is_prod: bool) -> Outcome<Arc<dyn OauthTokenValidatorTrait>>;
}

impl OauthConfigValidator for OauthConfig {
    fn validator(&self, is_prod: bool) -> Outcome<Arc<dyn OauthTokenValidatorTrait>> {
        match self {
            OauthConfig::BuiltIn => Err(Errors::security(
                "the built_in OAuth provider is not operational yet; use keycloak or static",
            )),
            OauthConfig::Keycloak(keycloak) if keycloak.strict => {
                let issuer = keycloak.issuer.clone().ok_or_else(|| {
                    Errors::security("oauth: strict keycloak needs the issuer of the realm")
                })?;
                Ok(Arc::new(VerifiedTokenValidator::new(
                    &keycloak.user_header,
                    issuer,
                    keycloak.audience.clone(),
                )))
            }
            OauthConfig::Keycloak(keycloak) => {
                Ok(Arc::new(ProxiedTokenValidator::new(&keycloak.user_header)))
            }
            OauthConfig::Static(user) => {
                if is_prod {
                    warn!("Production with the static OAuth provider: every request is {}", user.id());
                }
                Ok(Arc::new(FixedUserValidator::new(user.clone())))
            }
        }
    }
}
