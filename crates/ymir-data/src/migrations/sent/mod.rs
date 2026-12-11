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

mod m20260622_120020_grant;
mod m20260622_120021_interaction;
mod m20260622_120022_verification;
mod m20261027_120023_grant_rounds;
mod m20261027_120024_grant_rejected;
mod m20261110_120025_verification_reason;
mod m20261211_120026_request_uri_and_hints;

/// Every migration of the sent side, in order.
pub fn migrations() -> Vec<Box<dyn MigrationTrait>> {
    vec![
        Box::new(m20260622_120020_grant::Migration),
        Box::new(m20260622_120021_interaction::Migration),
        Box::new(m20260622_120022_verification::Migration),
        Box::new(m20261027_120023_grant_rounds::Migration),
        Box::new(m20261027_120024_grant_rejected::Migration),
        Box::new(m20261110_120025_verification_reason::Migration),
        Box::new(m20261211_120026_request_uri_and_hints::Migration),
    ]
}
