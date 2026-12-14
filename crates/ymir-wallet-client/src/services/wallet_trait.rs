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

use async_trait::async_trait;
use tokio::sync::RwLock;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::dids::{Did, DidDocument, Identity};
use ymir_data::entities::wallet::{did, key, vc};
#[cfg(feature = "gaiax")]
use ymir_gaiax::ComplianceRequest;
use ymir_oid4vc::issuance::CredentialOffer;
use ymir_oid4vc::verification::ResolvedRequest;

use crate::types::{DidSearch, PresentationChoice, PresentationPreview, WalletInfo};

/// A wallet: the identity in use, its DIDs, keys and credentials, and the OID4VCI/OID4VP flows.
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait WalletTrait: Send + Sync + 'static {
    // ===== IDENTITY ==============================================================================

    /// Takes the key and certificate now in the vault as the identity: a new key and a DID over
    /// it, made the default. The credentials of the former DID stay, but name the old one.
    async fn rebind_identity(&self) -> Outcome<()> {
        Err(Errors::not_impl("This wallet does not rebind its identity"))
    }

    /// Takes the wallet's default DID as the identity again.
    async fn link(&self) -> Outcome<()>;

    async fn get_wallet(&self) -> Outcome<WalletInfo>;

    /// The DID of the identity in use.
    async fn get_did(&self) -> Outcome<Did>;

    /// The DID document of the identity in use.
    async fn get_did_doc(&self) -> Outcome<DidDocument>;

    /// The identity in use, shared with the services that sign.
    fn get_identity(&self) -> Arc<RwLock<Identity>>;

    // ===== READ ==================================================================================

    async fn retrieve_did(&self, search: DidSearch) -> Outcome<did::Model>;

    async fn retrieve_default_did(&self) -> Outcome<did::Model>;

    async fn retrieve_all_dids(&self) -> Outcome<Vec<did::Model>>;

    async fn retrieve_key(&self, id: &str) -> Outcome<key::Model>;

    async fn retrieve_all_keys(&self) -> Outcome<Vec<key::Model>>;

    async fn retrieve_vc(&self, id: &str) -> Outcome<vc::Model>;

    async fn retrieve_all_vcs(&self) -> Outcome<Vec<vc::Model>>;

    // ===== WRITE =================================================================================

    async fn register_key(&self, plan: key::Plan) -> Outcome<key::Model>;

    async fn register_did(&self, plan: did::Plan) -> Outcome<did::Model>;

    async fn store_vc(&self, plan: vc::Plan) -> Outcome<vc::Model>;

    /// Makes `search` the default DID, and so the identity in use.
    async fn set_default_did(&self, search: DidSearch) -> Outcome<did::Model>;

    /// Attaches a stored key to a DID (for methods with several keys, e.g. `did:web`).
    async fn add_key_to_did(&self, search: DidSearch, key_id: String) -> Outcome<did::Model>;

    async fn remove_key_from_did(&self, search: DidSearch, key_id: String) -> Outcome<did::Model>;

    /// Which of the DID's keys signs.
    async fn set_default_key(&self, search: DidSearch, key_id: String) -> Outcome<did::Model>;

    // ===== DELETE ================================================================================

    async fn delete_key(&self, id: &str) -> Outcome<()>;

    /// Refuses the DID of the identity in use.
    async fn delete_did(&self, search: DidSearch) -> Outcome<()>;

    async fn delete_vc(&self, id: &str) -> Outcome<()>;

    // ===== OID4VCI ===============================================================================

    /// Claims the credentials of the OID4VCI offer at `uri`, in one go.
    async fn process_oid4vci(&self, uri: &str) -> Outcome<()> {
        let offer = self.resolve_oid4vci(uri).await?;
        self.accept_oid4vci(&offer).await
    }

    /// Reads the OID4VCI offer at `uri` without claiming it.
    async fn resolve_oid4vci(&self, uri: &str) -> Outcome<CredentialOffer>;

    /// Claims the credentials of `offer`, as [`Self::resolve_oid4vci`] gave it.
    async fn accept_oid4vci(&self, offer: &CredentialOffer) -> Outcome<()>;

    // ===== OID4VP ================================================================================

    /// Answers the OID4VP request at `uri` with what the wallet chooses, in one go; returns where
    /// the verifier sends the holder next (`redirect_uri`), if anywhere: a Gaia-X Dispatcher sends
    /// its credential offer.
    async fn process_oid4vp(&self, uri: &str) -> Outcome<Option<String>> {
        self.present_oid4vp(uri, None).await
    }

    /// Reads the OID4VP request at `uri` without answering it, with who the wallet checked sent it;
    /// a security error if it is not authentic.
    async fn resolve_oid4vp(&self, uri: &str) -> Outcome<ResolvedRequest>;

    /// What the wallet holds for the OID4VP request at `uri` and what it presents by default.
    async fn preview_oid4vp(&self, uri: &str) -> Outcome<PresentationPreview>;

    /// Presents to the OID4VP request at `uri` the credentials of `choice`, or the wallet's own
    /// without it; returns the verifier's `redirect_uri`, if any.
    async fn present_oid4vp(&self, uri: &str, choice: Option<PresentationChoice>) -> Outcome<Option<String>>;

    /// Tells the verifier of the OID4VP request at `uri` that the wallet will not present.
    async fn refuse_oid4vp(&self, uri: &str) -> Outcome<()>;

    // ===== GAIA-X ================================================================================

    /// Asks a Gaia-X compliance service for a credential by plain POST, and stores it.
    #[cfg(feature = "gaiax")]
    async fn request_compliance(&self, request: &ComplianceRequest) -> Outcome<vc::Model>;
}
