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

/// A trust service as the list describes it now (its history is not read).
#[derive(Clone, Debug, Default)]
pub struct ListedService {
    pub provider: String,
    pub name: String,
    /// The end of its ETSI URI, e.g. `CA/QC`.
    pub service_type: String,
    /// The end of its ETSI URI, e.g. `granted` or `withdrawn`.
    pub status: String,
    /// Base64 DER of its certificates.
    pub certs: Vec<String>,
}
