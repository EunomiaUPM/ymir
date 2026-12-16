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

//! How an event is classified: category, severity, outcome and delivery class.

use std::fmt::{Display, Formatter};
use std::str::FromStr;

use crate::config::EventSeverityLevel;
use opentelemetry::logs::Severity as OtelSeverity;
use serde::{Deserialize, Serialize};

/// High-level dataspace taxonomy of an event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventCategory {
    #[default]
    AuditLifecycle,
    UsageControl,
    Attestation,
    DataAccess,
    ResourceChange,
    Security,
    Diagnostic,
}

impl EventCategory {
    /// Canonical PascalCase identifier stored in envelopes and indexes.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AuditLifecycle => "AuditLifecycle",
            Self::UsageControl => "UsageControl",
            Self::Attestation => "Attestation",
            Self::DataAccess => "DataAccess",
            Self::ResourceChange => "ResourceChange",
            Self::Security => "Security",
            Self::Diagnostic => "Diagnostic",
        }
    }

    /// Lowercase kebab-case slug used for Kafka `ByCategory` topic routing.
    pub fn as_kebab_str(&self) -> &'static str {
        match self {
            Self::AuditLifecycle => "audit-lifecycle",
            Self::UsageControl => "usage-control",
            Self::Attestation => "attestation",
            Self::DataAccess => "data-access",
            Self::ResourceChange => "resource-change",
            Self::Security => "security",
            Self::Diagnostic => "diagnostic",
        }
    }
}

impl Display for EventCategory {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EventCategory {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auditlifecycle" | "audit_lifecycle" | "audit-lifecycle" => Ok(Self::AuditLifecycle),
            "usagecontrol" | "usage_control" | "usage-control" => Ok(Self::UsageControl),
            "attestation" => Ok(Self::Attestation),
            "dataaccess" | "data_access" | "data-access" => Ok(Self::DataAccess),
            "resourcechange" | "resource_change" | "resource-change" => Ok(Self::ResourceChange),
            "security" => Ok(Self::Security),
            "diagnostic" => Ok(Self::Diagnostic),
            other => Err(format!("unknown event category '{other}'")),
        }
    }
}

/// Ordered event severity aligned with `EventSeverityLevel` and OTel Logs.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum EventSeverity {
    Debug,
    #[default]
    Info,
    Warn,
    Error,
    Critical,
}

impl EventSeverity {
    /// Canonical PascalCase severity string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Debug => "Debug",
            Self::Info => "Info",
            Self::Warn => "Warn",
            Self::Error => "Error",
            Self::Critical => "Critical",
        }
    }

    /// Maps into OpenTelemetry log severity numbers.
    pub fn to_otel_severity(&self) -> OtelSeverity {
        match self {
            Self::Debug => OtelSeverity::Debug,
            Self::Info => OtelSeverity::Info,
            Self::Warn => OtelSeverity::Warn,
            Self::Error => OtelSeverity::Error,
            Self::Critical => OtelSeverity::Fatal,
        }
    }

    /// Maps into OpenTelemetry uppercase severity text.
    pub fn as_otel_text(&self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
            Self::Critical => "FATAL",
        }
    }
}

impl From<EventSeverityLevel> for EventSeverity {
    fn from(level: EventSeverityLevel) -> Self {
        match level {
            EventSeverityLevel::Debug => Self::Debug,
            EventSeverityLevel::Info => Self::Info,
            EventSeverityLevel::Warn => Self::Warn,
            EventSeverityLevel::Error => Self::Error,
            EventSeverityLevel::Critical => Self::Critical,
        }
    }
}

impl Display for EventSeverity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EventSeverity {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "debug" => Ok(Self::Debug),
            "info" => Ok(Self::Info),
            "warn" | "warning" => Ok(Self::Warn),
            "error" => Ok(Self::Error),
            "critical" | "fatal" => Ok(Self::Critical),
            other => Err(format!("unknown event severity '{other}'")),
        }
    }
}

/// Outcome of the action reported by the event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventOutcome {
    Success,
    Denied,
    Failed,
    Pending,
}

impl EventOutcome {
    /// Canonical PascalCase outcome string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Success => "Success",
            Self::Denied => "Denied",
            Self::Failed => "Failed",
            Self::Pending => "Pending",
        }
    }
}

impl Display for EventOutcome {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EventOutcome {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "success" => Ok(Self::Success),
            "denied" => Ok(Self::Denied),
            "failed" => Ok(Self::Failed),
            "pending" => Ok(Self::Pending),
            other => Err(format!("unknown event outcome '{other}'")),
        }
    }
}

/// Durability classification distinguishing audited business/governance events from high-volume telemetry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeliveryClass {
    #[default]
    AuditDurable,
    TelemetryStream,
}

impl DeliveryClass {
    /// Canonical PascalCase delivery class label.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AuditDurable => "AuditDurable",
            Self::TelemetryStream => "TelemetryStream",
        }
    }
}

impl Display for DeliveryClass {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for DeliveryClass {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auditdurable" | "audit_durable" | "audit-durable" => Ok(Self::AuditDurable),
            "telemetrystream" | "telemetry_stream" | "telemetry-stream" => {
                Ok(Self::TelemetryStream)
            }
            other => Err(format!("unknown delivery class '{other}'")),
        }
    }
}
