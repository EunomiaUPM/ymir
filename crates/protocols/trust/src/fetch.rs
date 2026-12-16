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

use ymir_core::client::{ClientTrait, http_client};
use ymir_core::errors::{Errors, Outcome};

/// The body at `url` (a CRL, a trusted list), refused unless it answers 2xx.
pub(crate) async fn fetch(url: &str) -> Outcome<Vec<u8>> {
    let response = http_client().get(url, None).await?;
    if !response.status().is_success() {
        return Err(Errors::read(
            url,
            format!("{url} answered {}", response.status()),
        ));
    }
    let body = response
        .bytes()
        .await
        .map_err(|e| Errors::read(url, format!("{url} not read")).with_source(e))?;
    Ok(body.to_vec())
}
