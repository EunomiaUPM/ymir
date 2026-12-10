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

//! Keystore as a composable module: parameters and secrets.

use std::sync::Arc;

use crate::http::KeystoreRouter;
use crate::identity::IdentityStore;
use crate::listener::KeystoreListener;
use crate::trust_list::TrustListWorker;
use crate::services::parameters::ParameterStore;
use crate::services::secrets::SecretStore;
use ymir_trust::CertTrust;
use crate::setup::context::AppContext;
use axum::Router;
use sea_orm_migration::MigrationTrait;
use ymir_config::traits::{ApiConfigTrait, CommonConfigTrait};
use ymir_events::EventSinkTrait;
use ymir_module_loader::root_context::RootContext;
use ymir_module_loader::service_module::ServiceModuleTrait;
use ymir_module_loader::workers::BackgroundWorker;
use ymir_vault::VaultService;

/// Keystore as a module: parameters and secrets under `{api}/keystore`, plus the routers the host
/// nests there ([`with_routes`](Self::with_routes)).
pub struct KeystoreModule {
    prefix: String,
    ctx: AppContext,
    extra: Vec<(String, Router)>,
    per_user: bool,
    vault: Arc<VaultService>,
    listeners: Vec<KeystoreListener>,
    trust_list: Option<TrustListWorker>,
}

impl KeystoreModule {
    /// Builds the stores on the shared root context.
    pub fn compose<C: CommonConfigTrait>(
        config: &C,
        root: &RootContext,
        events: Arc<dyn EventSinkTrait>,
    ) -> Self {
        let (parameter_svc, secret_svc) = Self::build_stores(root, events);
        Self::compose_with_stores(config, root, parameter_svc, secret_svc)
    }

    /// Composes the module reusing pre-built parameter and secret stores.
    pub fn compose_with_stores<C: CommonConfigTrait>(
        config: &C,
        root: &RootContext,
        parameter_svc: Arc<dyn ParameterStore<serde_json::Value>>,
        secret_svc: Arc<dyn SecretStore>,
    ) -> Self {
        Self {
            prefix: format!("{}/keystore", config.common().get_api_version()),
            ctx: AppContext::from_stores(parameter_svc, secret_svc, root),
            extra: Vec::new(),
            per_user: true,
            vault: root.vault.clone(),
            listeners: Vec::new(),
            trust_list: None,
        }
    }

    /// The agent's certificate and key under `{api}/keystore/identity`; the example certificates of
    /// the repos count as test ones.
    pub fn with_identity(self) -> Self {
        let test = crate::identity::EXAMPLE_FINGERPRINTS
            .map(String::from)
            .to_vec();
        let identity = IdentityStore::new(self.vault.clone(), self.parameter_store(), test);
        self.with_routes(crate::routes::identity::PREFIX, identity.router())
    }

    /// [`with_identity`](Self::with_identity), also saying whether the certificate's chain reaches
    /// a trust anchor of `trust` (as a notice: an untrusted certificate is still accepted).
    pub fn with_identity_trust(self, trust: Arc<dyn CertTrust>) -> Self {
        let test = crate::identity::EXAMPLE_FINGERPRINTS.map(String::from).to_vec();
        let identity = IdentityStore::new(self.vault.clone(), self.parameter_store(), test).with_trust(trust);
        self.with_routes(crate::routes::identity::PREFIX, identity.router())
    }

    /// The worker that keeps the anchors of the EU trusted lists (`/trust/eu-list`).
    pub fn with_trust_list(mut self, worker: TrustListWorker) -> Self {
        self.trust_list = Some(worker);
        self
    }

    /// A worker that reacts to writes of one system parameter.
    pub fn with_listener(mut self, listener: KeystoreListener) -> Self {
        self.listeners.push(listener);
        self
    }

    /// Serves only the system scope (`{api}/keystore/system/…`).
    pub fn system_only(mut self) -> Self {
        self.per_user = false;
        self
    }

    /// Another router under `{api}/keystore{prefix}`, behind the keystore's OAuth guard.
    pub fn with_routes(mut self, prefix: impl Into<String>, router: Router) -> Self {
        self.extra.push((prefix.into(), router));
        self
    }

    /// This module's parameter store, e.g. for a [`LiveConfig`](crate::LiveConfig) of the host.
    pub fn parameter_store(&self) -> Arc<dyn ParameterStore<serde_json::Value>> {
        self.ctx.parameter_svc.clone()
    }

    /// Parameter and secret stores alone, for crates that read the keystore in-process.
    pub fn build_stores(
        root: &RootContext,
        events: Arc<dyn EventSinkTrait>,
    ) -> (
        Arc<dyn ParameterStore<serde_json::Value>>,
        Arc<dyn SecretStore>,
    ) {
        AppContext::build_stores(root, events)
    }

    /// Static, so the hosting agent's migrator can list them.
    pub fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        crate::get_keystore_migrations()
    }
}

impl ServiceModuleTrait for KeystoreModule {
    fn name(&self) -> &'static str {
        "keystore"
    }

    fn migrations(&self) -> Vec<Box<dyn MigrationTrait>> {
        Self::migrations()
    }

    fn workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        let listeners = self.listeners.iter().cloned().map(|l| Box::new(l) as Box<dyn BackgroundWorker>);
        let trust_list = self.trust_list.iter().cloned().map(|w| Box::new(w) as Box<dyn BackgroundWorker>);
        listeners.chain(trust_list).collect()
    }

    fn http(&self) -> Option<(String, Router)> {
        let ctx = &self.ctx;
        let mut router = KeystoreRouter::new(
            ctx.parameter_svc.clone(),
            ctx.secret_svc.clone(),
            ctx.oauth_validator.clone(),
        );
        for (prefix, extra) in &self.extra {
            router = router.nest(prefix.clone(), extra.clone());
        }
        if !self.per_user {
            router = router.system_only();
        }
        Some((self.prefix.clone(), router.router()))
    }
}
