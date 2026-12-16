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

//! Keystore as a composable module: parameters and secrets, and what the host adds to it.

use std::sync::Arc;

use axum::Router;
use sea_orm_migration::MigrationTrait;
use ymir_core::config::address::AddressConfigTrait;
use ymir_events::EventSinkTrait;
use ymir_module_loader::{AgentModuleTrait, BackgroundWorker, RootContext};
use ymir_oauth::token_validator::OauthTokenValidatorTrait;
use ymir_trust::CertTrustTrait;
use ymir_vault::VaultTrait;

use crate::data::migrations::get_keystore_migrations;
use crate::data::repo::VaultSecretRepo;
use crate::data::repo::sea_orm::{SeaOrmParameterRepo, SeaOrmSecretRepo};
use crate::http::{
    ConfigSectionsRouter, IdentityRouter, IdentityRoutes, KeystoreRouter, LiveRoutes,
};
use crate::services::parameters::{ParameterStore, ParameterStoreTrait};
use crate::services::secrets::{SecretStore, SecretStoreTrait};
use crate::system::{
    ConfigSections, EXAMPLE_FINGERPRINTS, IdentityStore, KeystoreListener, TrustListWorker,
};

/// The parameter and secret stores, for crates that read the keystore in-process.
#[derive(Clone)]
pub struct KeystoreStores {
    pub parameters: Arc<dyn ParameterStoreTrait>,
    pub secrets: Arc<dyn SecretStoreTrait>,
}

impl KeystoreStores {
    /// Parameters in the database; secret values in the vault, their metadata in the database.
    pub fn build(root: &RootContext, events: Arc<dyn EventSinkTrait>) -> Self {
        let parameter_repo = Arc::new(SeaOrmParameterRepo::new(root.db.clone()));
        let secret_repo = Arc::new(VaultSecretRepo::new(
            root.vault.clone(),
            Arc::new(SeaOrmSecretRepo::new(root.db.clone())),
        ));
        Self {
            parameters: Arc::new(
                ParameterStore::new(parameter_repo).with_event_sink(events.clone()),
            ),
            secrets: Arc::new(SecretStore::new(secret_repo).with_event_sink(events)),
        }
    }
}

/// Keystore as a module: parameters and secrets under `{api}/keystore`, plus the routers the host
/// nests there ([`with_routes`](Self::with_routes)).
pub struct KeystoreModule {
    prefix: String,
    stores: KeystoreStores,
    validator: Arc<dyn OauthTokenValidatorTrait>,
    vault: Arc<dyn VaultTrait>,
    extra: Vec<(String, Router)>,
    per_user: bool,
    listeners: Vec<KeystoreListener>,
    trust_list: Option<TrustListWorker>,
}

impl KeystoreModule {
    /// Builds the stores on the shared root context.
    pub fn compose(
        config: &impl AddressConfigTrait,
        root: &RootContext,
        events: Arc<dyn EventSinkTrait>,
    ) -> Self {
        Self::compose_with_stores(config, root, KeystoreStores::build(root, events))
    }

    /// Reuses stores the host already built, so both share them (and the secrets' cache).
    pub fn compose_with_stores(
        config: &impl AddressConfigTrait,
        root: &RootContext,
        stores: KeystoreStores,
    ) -> Self {
        Self {
            prefix: format!("{}/keystore", config.api_path()),
            stores,
            validator: root.validator.clone(),
            vault: root.vault.clone(),
            extra: Vec::new(),
            per_user: true,
            listeners: Vec::new(),
            trust_list: None,
        }
    }

    /// The agent's certificate and key under `{api}/keystore/identity`; the example certificates of
    /// the repos count as test ones.
    pub fn with_identity(self) -> Self {
        let identity = self.identity_store();
        self.with_identity_routes(identity)
    }

    /// [`with_identity`](Self::with_identity), also saying whether the certificate's chain reaches
    /// a trust anchor of `trust` (as a notice: an untrusted certificate is still accepted).
    pub fn with_identity_trust(self, trust: Arc<dyn CertTrustTrait>) -> Self {
        let identity = self.identity_store().with_trust(trust);
        self.with_identity_routes(identity)
    }

    /// The worker that keeps the anchors of the EU trusted lists (`/trust/eu-list`).
    pub fn with_trust_list(mut self, worker: TrustListWorker) -> Self {
        self.trust_list = Some(worker);
        self
    }

    /// Serves the editable config sections under `{api}/keystore/live`; load them first
    /// ([`ConfigSections::load_saved`]).
    pub fn with_sections(self, sections: ConfigSections) -> Self {
        self.with_routes(
            LiveRoutes::PREFIX,
            ConfigSectionsRouter::new(sections).router(),
        )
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

    /// This module's parameter store, e.g. for the host's [`ConfigSections`].
    pub fn parameter_store(&self) -> Arc<dyn ParameterStoreTrait> {
        self.stores.parameters.clone()
    }

    /// Static, so the hosting agent's migrator can list them.
    pub fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        get_keystore_migrations()
    }

    fn identity_store(&self) -> IdentityStore {
        let test = EXAMPLE_FINGERPRINTS.map(String::from).to_vec();
        IdentityStore::new(self.vault.clone(), self.parameter_store(), test)
    }

    fn with_identity_routes(self, identity: IdentityStore) -> Self {
        self.with_routes(
            IdentityRoutes::PREFIX,
            IdentityRouter::new(identity).router(),
        )
    }
}

impl AgentModuleTrait for KeystoreModule {
    fn name(&self) -> &'static str {
        "keystore"
    }

    fn migrations(&self) -> Vec<Box<dyn MigrationTrait>> {
        Self::migrations()
    }

    fn workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        let listeners = self
            .listeners
            .iter()
            .cloned()
            .map(|l| Box::new(l) as Box<dyn BackgroundWorker>);
        let trust_list = self
            .trust_list
            .iter()
            .cloned()
            .map(|w| Box::new(w) as Box<dyn BackgroundWorker>);
        listeners.chain(trust_list).collect()
    }

    fn http(&self) -> Option<(String, Router)> {
        let mut router = KeystoreRouter::new(
            self.stores.parameters.clone(),
            self.stores.secrets.clone(),
            self.validator.clone(),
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
