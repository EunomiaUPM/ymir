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

use super::{Did, DidType};
use crate::integrity::ProofPurpose;
use crate::keys::PublicKey;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::impl_serde_via_str;

/// A key id: a DID URL with the fragment of a verification method (`did:…#frag`).
#[derive(Clone, Debug, PartialEq)]
pub struct Kid {
    did: Did,
    frag_id: String,
}

impl Kid {
    pub fn new(did: Did, frag_id: impl Into<String>) -> Self {
        Self {
            did,
            frag_id: frag_id.into(),
        }
    }

    /// Parses `did:…#frag`; the fragment is required.
    pub fn parse(kid: &str) -> Outcome<Kid> {
        let (did, frag_id) = kid.split_once('#').ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                format!("Kid '{kid}' must include a fragment"),
            )
        })?;

        if frag_id.is_empty() {
            return Err(Errors::format(
                BadFormat::Received,
                format!("Kid '{kid}' has an empty fragment"),
            ));
        }

        Ok(Kid {
            frag_id: frag_id.to_string(),
            did: Did::parse(did)?,
        })
    }

    /// The method of its DID.
    pub fn r#type(&self) -> DidType {
        self.did.r#type()
    }

    pub fn did(&self) -> &Did {
        &self.did
    }

    /// Resolves its DID and returns the key, if the document authorises it for `purpose`.
    pub async fn get_key(&self, purpose: &ProofPurpose) -> Outcome<PublicKey> {
        self.did.resolve().await?.resolve_key(self, purpose)
    }
}

impl Display for Kid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}#{}", self.did, self.frag_id)
    }
}

impl FromStr for Kid {
    type Err = Errors;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Kid::parse(s)
    }
}

impl_serde_via_str!(Kid);
