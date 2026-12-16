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

use serde_json::{Map, Value, json};
use ymir_crypto::keys::Alg;
use ymir_vc::types::VcFormat;

/// The Verifier's metadata sent with its requests (§5.1, §11.1): the credential formats and
/// signature algorithms it accepts.
pub fn client_metadata() -> Value {
    let mut formats = Map::new();
    formats.insert(
        VcFormat::JwtVcJson.to_string(),
        json!({ "alg_values": Alg::supported() }),
    );
    json!({ "vp_formats_supported": formats })
}

#[cfg(test)]
mod tests {
    use super::client_metadata;

    /// The metadata names `jwt_vc_json` and its algorithms by their JOSE identifiers.
    #[test]
    fn client_metadata_lists_formats_and_algorithms() {
        let metadata = client_metadata();
        let algs = &metadata["vp_formats_supported"]["jwt_vc_json"]["alg_values"];
        assert!(algs.as_array().unwrap().iter().any(|a| a == "EdDSA"));
    }
}
