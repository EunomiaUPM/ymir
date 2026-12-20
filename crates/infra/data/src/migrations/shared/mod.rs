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

//! Tables both sides may use: each consumer runs the ones it needs, each with all its migrations.

use sea_orm_migration::MigrationTrait;

mod m20260622_120000_participants;
mod m20260622_120001_resource_requests;
mod m20260622_120002_issuances;
mod m20261001_120000_participant_relations;

pub fn participant() -> Vec<Box<dyn MigrationTrait>> {
    vec![Box::new(m20260622_120000_participants::Migration)]
}

pub fn participant_relation() -> Vec<Box<dyn MigrationTrait>> {
    vec![Box::new(m20261001_120000_participant_relations::Migration)]
}

pub fn resource_request() -> Vec<Box<dyn MigrationTrait>> {
    vec![Box::new(m20260622_120001_resource_requests::Migration)]
}

pub fn issuance() -> Vec<Box<dyn MigrationTrait>> {
    vec![Box::new(m20260622_120002_issuances::Migration)]
}
