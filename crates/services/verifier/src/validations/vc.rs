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

use chrono::Utc;
use serde_json::Value;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::utils::{ensure_active, ensure_not_expired};
use ymir_crypto::Verified;
use ymir_crypto::capabilities::Verifier;
use ymir_crypto::dids::Did;
use ymir_crypto::jwt::{Jwt, JwtCheck, JwtHeaderTrait};
use ymir_vc::Rejection;
use ymir_vc::status::VcStatusCheck;
use ymir_vc::vcs::{VcClaimsExt, VcPayload};

use super::{Binding, PresentedVc};

/// One credential of a presentation: signature, issuer, id, dates, whose it is and its status.
pub async fn verify_vc(vc_token: &str, holder_did: &Did) -> Outcome<PresentedVc> {
    let vc = Jwt::<VcPayload>::parse(vc_token)?;
    let vc = Verifier::verify_enveloped(vc, JwtCheck::did(None)).await?;
    validate_vc_issuer(&vc)?;
    validate_vc_id(&vc)?;
    // TODO: trusted-issuer list once available (DCQL trusted_authorities)
    validate_valid_from(&vc)?;
    validate_valid_until(&vc)?;
    let checked = validate_vc_binding(vc, holder_did)?;
    VcStatusCheck::check(&checked.vc).await?;
    Ok(checked)
}

/// Whose the credential is: its subject is the holder or, with `gaiax`, one the holder issued about
/// itself or a registration number or label linked by a legal person of the holder.
pub(super) fn validate_vc_binding(
    jwt: Verified<Jwt<VcPayload>>,
    holder_did: &Did,
) -> Outcome<PresentedVc> {
    let subject = jwt
        .claims()
        .vc_doc()
        .credential_subject
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if subject == holder_did.id() {
        validate_vc_sub(&jwt, holder_did)?;
        return Ok(PresentedVc {
            vc: jwt,
            binding: Binding::Subject,
        });
    }
    #[cfg(feature = "gaiax")]
    return super::gaiax::bind_to_holder(jwt, subject, holder_did);
    #[cfg(not(feature = "gaiax"))]
    Err(Errors::security(
        "VC credentialSubject does not match holder",
    ))
}

pub(super) fn validate_vc_issuer(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    let claims = jwt.claims();
    let issuer = jwt.kid()?.did().id();
    check_eq_opt(claims.iss(), issuer, "VCT iss & kid")?;
    if claims.vc_doc().issuer.id() != issuer {
        return Err(Errors::security("VCT token issuer & kid does not match"));
    }
    Ok(())
}

pub(super) fn validate_vc_id(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    let claims = jwt.claims();
    check_eq_opt(claims.jti(), &claims.vc_doc().id, "VCT jti and vc id")
}

pub(super) fn validate_vc_sub(jwt: &Verified<Jwt<VcPayload>>, holder_did: &Did) -> Outcome<()> {
    let claims = jwt.claims();
    let cred_sub_id = claims
        .vc_doc()
        .credential_subject
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "credentialSubject.id missing or not a string",
            )
        })?;

    check_eq_opt(
        claims.sub(),
        holder_did.id(),
        "VCT sub & and holder from vp",
    )?;
    if cred_sub_id != holder_did.id() {
        return Err(Errors::security(
            "VC credentialSubject does not match holder",
        ));
    }
    Ok(())
}

pub(super) fn validate_valid_from(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    let claims = jwt.claims();
    if let Some(nbf) = claims.nbf() {
        ensure_active(nbf).map_err(|_| Rejection::NotYetValid.error("nbf"))?;
    }
    if let Some(iat) = claims.iat() {
        ensure_active(iat).map_err(|_| Rejection::NotYetValid.error("iat"))?;
    }
    if let Some(valid_from) = claims.vc_doc().valid_from {
        if valid_from > Utc::now() {
            return Err(Rejection::NotYetValid.error("validFrom"));
        }
    }
    Ok(())
}

pub(super) fn validate_valid_until(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    let claims = jwt.claims();
    if let Some(exp) = claims.exp() {
        ensure_not_expired(exp).map_err(|_| Rejection::Expired.error("exp"))?;
    }
    if let Some(valid_until) = claims.vc_doc().valid_until {
        if Utc::now() > valid_until {
            return Err(Rejection::Expired.error("validUntil"));
        }
    }
    Ok(())
}

pub(super) fn check_eq_opt(actual: Option<&str>, expected: &str, ctx: &str) -> Outcome<()> {
    if let Some(a) = actual {
        if a != expected {
            return Err(Errors::security(format!("{ctx} does not match")));
        }
    }
    Ok(())
}
