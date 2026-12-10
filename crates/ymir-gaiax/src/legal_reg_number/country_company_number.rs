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

use serde::{Deserialize, Serialize};

/// `gx:CountryCompanyNumber`: a company number of a national scheme (ontology 2.5.0).
#[derive(Debug, Serialize, Deserialize)]
pub struct CountryCompanyNumber {
    pub id: String,
    #[serde(rename = "gx:countryCompanyNumber")]
    pub country_company_number: String,
    /// The numbering scheme, unique within the country.
    #[serde(
        rename = "gx:companyNumberQualifier",
        skip_serializing_if = "Option::is_none"
    )]
    pub company_number_qualifier: Option<String>,
    #[serde(rename = "gx:countryCode")]
    pub country_code: String,
}
