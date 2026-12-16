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

//! Config logging.

use serde::Serialize;
use tracing::info;

use crate::errors::{Errors, Outcome};

/// Logs the config as a table.
pub fn show_table(config: &impl Serialize) -> Outcome<()> {
    let table = json_to_table::json_to_table(
        &serde_json::to_value(config)
            .map_err(|e| Errors::parse("Error with config table").with_source(e))?,
    )
    .collapse()
    .to_string();
    info!("Current Config:\n{}", table);
    Ok(())
}
