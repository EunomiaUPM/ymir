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

//! Gaia-X credentials: legal person, registration numbers, issuer terms, labels and compliance.

pub mod cert_numbers;
mod compliance_request;
pub mod gx_issuer;
pub mod gx_label;
pub mod legal_person;
pub mod legal_reg_number;
pub mod rules;
pub mod vc_types;

pub use compliance_request::ComplianceRequest;
