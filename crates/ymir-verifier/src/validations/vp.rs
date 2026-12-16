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

use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::Verified;
use ymir_crypto::jwt::{Jwt, JwtHeaderTrait};
use ymir_oid4vc::entities::received_verification::Model;
use ymir_vc::vps::{VpClaimsExt, VpPayload};

use super::vc::check_eq_opt;

/// The presentation answers this request: it carries the verification's nonce.
pub(crate) fn validate_nonce(jwt: &Verified<Jwt<VpPayload>>, model: &Model) -> Outcome<()> {
    if let Some(nonce) = jwt.claims().nonce() {
        if &model.nonce != nonce {
            return Err(Errors::security("Invalid nonce, it does not match"));
        }
    } else {
        return Err(Errors::security("Missing nonce in request"));
    }

    Ok(())
}

/// The presentation's `sub`, `iss` and `holder`, when present, are the DID that signed it.
pub fn validate_vp_holder(jwt: &Verified<Jwt<VpPayload>>) -> Outcome<()> {
    let holder = jwt.kid()?.did().id();
    let claims = jwt.claims();
    check_eq_opt(claims.sub(), holder, "VPT sub & kid")?;
    check_eq_opt(claims.iss(), holder, "VPT iss & kid")?;
    check_eq_opt(
        claims.vp_doc().holder.as_deref(),
        holder,
        "VP holder & kid",
    )?;
    Ok(())
}
