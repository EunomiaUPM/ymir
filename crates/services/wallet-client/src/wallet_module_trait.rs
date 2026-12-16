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

use async_trait::async_trait;
use ymir_core::errors::Outcome;
use ymir_crypto::dids::{DidBuilder, DidDocument, DidService};
use ymir_crypto::entities::{did, key};
use ymir_vc::entities::vc;

use crate::HasWallet;
use crate::types::{DidSearch, Oid4vcUri, WalletInfo};

/// The wallet module: what the agent's API does with its wallet, over [`WalletTrait`](crate::WalletTrait).
#[async_trait]
pub trait WalletModuleTrait: HasWallet + Send + Sync + 'static {
    // ===== IDENTITY ==============================================================================

    async fn link(&self) -> Outcome<()> {
        self.wallet().link().await
    }

    /// Whether the wallet answers and has a default DID.
    async fn is_linked(&self) -> bool {
        self.wallet().retrieve_default_did().await.is_ok()
    }

    async fn get_did_doc(&self) -> Outcome<DidDocument> {
        Ok(self.wallet().get_identity().get().did_doc().clone())
    }

    // ===== KEYS AND DIDS =========================================================================

    /// Registers a private key (PEM) under a new id.
    async fn register_key(&self, pem: String, alias: Option<String>) -> Outcome<key::Model> {
        let plan = key::Plan {
            id: format!("crypto/keys/{}", uuid::Uuid::new_v4()),
            alias: alias.unwrap_or_default(),
            pem,
        };
        self.wallet().register_key(plan).await
    }

    /// Registers a DID over stored keys.
    async fn register_did(
        &self,
        builder: DidBuilder,
        keys_id: Vec<String>,
        alias: Option<String>,
        service: Option<Vec<DidService>>,
    ) -> Outcome<did::Model> {
        let plan = did::Plan {
            alias: alias.unwrap_or_default(),
            builder,
            keys: keys_id,
            service,
            cert: None,
        };
        self.wallet().register_did(plan).await
    }

    async fn set_default_did(&self, search: DidSearch) -> Outcome<did::Model> {
        self.wallet().set_default_did(search).await
    }

    async fn add_key_to_did(&self, search: DidSearch, key_id: String) -> Outcome<did::Model> {
        self.wallet().add_key_to_did(search, key_id).await
    }

    async fn remove_key_from_did(&self, search: DidSearch, key_id: String) -> Outcome<did::Model> {
        self.wallet().remove_key_from_did(search, key_id).await
    }

    async fn set_default_key(&self, search: DidSearch, key_id: String) -> Outcome<did::Model> {
        self.wallet().set_default_key(search, key_id).await
    }

    // ===== DELETE ================================================================================

    async fn delete_key(&self, id: &str) -> Outcome<()> {
        self.wallet().delete_key(id).await
    }

    /// Refuses the DID of the identity in use.
    async fn delete_did(&self, search: DidSearch) -> Outcome<()> {
        self.wallet().delete_did(search).await
    }

    async fn delete_credential(&self, id: &str) -> Outcome<()> {
        self.wallet().delete_vc(id).await
    }

    // ===== OID4VCI ===============================================================================

    /// Claims the credentials of an OID4VCI offer.
    async fn process_oid4vci(&self, payload: Oid4vcUri) -> Outcome<()> {
        self.wallet().process_oid4vci(&payload.uri).await
    }

    // ===== OID4VP ================================================================================

    /// Answers an OID4VP request.
    async fn process_oid4vp(&self, payload: Oid4vcUri) -> Outcome<()> {
        self.wallet().process_oid4vp(&payload.uri).await.map(|_| ())
    }

    // ===== READ ==================================================================================

    async fn get_wallet_info(&self) -> Outcome<WalletInfo> {
        self.wallet().get_wallet().await
    }

    /// The DID of the identity in use, as a string.
    async fn get_wallet_did(&self) -> Outcome<String> {
        Ok(self.wallet().get_identity().get().did().id().to_string())
    }

    async fn get_wallet_credentials(&self) -> Outcome<Vec<vc::Model>> {
        self.wallet().retrieve_all_vcs().await
    }

    async fn get_wallet_keys(&self) -> Outcome<Vec<key::Model>> {
        self.wallet().retrieve_all_keys().await
    }
}
