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

use sea_orm_migration::MigrationTrait;

mod m20260622_120010_grant;
mod m20260622_120011_interaction;
mod m20260622_120012_verification;
mod m20261027_120013_grant_rounds;
mod m20261027_120014_grant_rejected;
mod m20261211_120015_received_names;

/// Every migration of the received side, in order.
pub fn migrations() -> Vec<Box<dyn MigrationTrait>> {
    vec![
        Box::new(m20260622_120010_grant::Migration),
        Box::new(m20260622_120011_interaction::Migration),
        Box::new(m20260622_120012_verification::Migration),
        Box::new(m20261027_120013_grant_rounds::Migration),
        Box::new(m20261027_120014_grant_rejected::Migration),
        Box::new(m20261211_120015_received_names::Migration),
    ]
}
