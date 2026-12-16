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

//! Who performed the action an event reports.

use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use ymir_core::types::access::UserTrait;

/// Identity class of the actor that initiated the event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActorType {
    HumanUser,
    PeerParticipant,
    AgentService,
    #[default]
    SystemWorker,
    Anonymous,
}

impl ActorType {
    /// Canonical PascalCase actor type label.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HumanUser => "HumanUser",
            Self::PeerParticipant => "PeerParticipant",
            Self::AgentService => "AgentService",
            Self::SystemWorker => "SystemWorker",
            Self::Anonymous => "Anonymous",
        }
    }
}

impl Display for ActorType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ActorType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "humanuser" | "human_user" | "human-user" => Ok(Self::HumanUser),
            "peerparticipant" | "peer_participant" | "peer-participant" => {
                Ok(Self::PeerParticipant)
            }
            "agentservice" | "agent_service" | "agent-service" => Ok(Self::AgentService),
            "systemworker" | "system_worker" | "system-worker" => Ok(Self::SystemWorker),
            "anonymous" => Ok(Self::Anonymous),
            other => Err(format!("unknown actor type '{other}'")),
        }
    }
}

/// Actor that triggered the action recorded by an event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventActor {
    pub actor_type: ActorType,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub participant_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

impl EventActor {
    /// Actor derived from an authenticated API user.
    pub fn human(user: &impl UserTrait) -> Self {
        Self {
            actor_type: ActorType::HumanUser,
            id: user.id().to_string(),
            participant_id: None,
            role: Some(user.role().to_string()),
        }
    }

    /// Actor representing a remote peer participant (DID / URN).
    pub fn peer(participant_id: impl Into<String>, role: Option<String>) -> Self {
        let did = participant_id.into();
        Self {
            actor_type: ActorType::PeerParticipant,
            id: did.clone(),
            participant_id: Some(did),
            role,
        }
    }

    /// Actor representing a service principal or microservice.
    pub fn agent(service_id: impl Into<String>, participant_id: Option<String>) -> Self {
        Self {
            actor_type: ActorType::AgentService,
            id: service_id.into(),
            participant_id,
            role: None,
        }
    }

    /// Internal background worker or boot actor.
    pub fn system() -> Self {
        Self {
            actor_type: ActorType::SystemWorker,
            id: "system".to_string(),
            participant_id: None,
            role: Some("/system".to_string()),
        }
    }

    /// Unauthenticated external request actor.
    pub fn anonymous() -> Self {
        Self {
            actor_type: ActorType::Anonymous,
            id: "anonymous".to_string(),
            participant_id: None,
            role: None,
        }
    }
}
