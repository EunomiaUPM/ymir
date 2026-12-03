use std::str::FromStr;

use chrono::Utc;
use serde_json::Value;
use tracing::info;
use ymir_vc::VcStatusCheck;
use ymir_crypto::capabilities::Verifier;
use ymir_data::entities::received::verification::Model;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_crypto::dids::Did;
use ymir_crypto::jwt::{Jwt, JwtHeaderTrait};
use ymir_vc::{VcPayload, VcType};
use ymir_vc::Rejection;
use ymir_vc::vps::VpPayload;
use ymir_core::utils::{has_expired, is_active};
use ymir_crypto::Verified;
use super::gaiax::{LINKED_TYPES, SELF_ISSUED_TYPES};
pub use super::gaiax::check_bindings;

pub(in crate::services::verifier) fn validate_nonce(jwt: &Verified<Jwt<VpPayload>>, model: &Model) -> Outcome<()> {
    info!("Validating nonce");
    if let Some(nonce) = jwt.claims().nonce() {
        if &model.nonce != nonce {
            return Err(Errors::security("Invalid nonce, it does not match", None));
        }
    } else {
        return Err(Errors::security("Missing nonce in request", None));
    }

    info!("VPT nonce matches");
    Ok(())
}

pub fn validate_vp_holder(jwt: &Verified<Jwt<VpPayload>>) -> Outcome<()> {
    info!("Validating VP subject");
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

pub(in crate::services::verifier) fn validate_vp_id(jwt: &Verified<Jwt<VpPayload>>, model: &Model) -> Outcome<()> {
    info!("Validating vp id");
    if model.id != jwt.claims().vp_doc().id {
        return Err(Errors::security("Invalid id, it does not match", None));
    }
    info!("Exchange is valid");
    Ok(())
}

pub(in crate::services::verifier) fn validate_vc_issuer(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    info!("Validating VC issuer");
    let claims = jwt.claims();
    let issuer = jwt.kid()?.did().id();
    check_eq_opt(claims.iss(), issuer, "VCT iss & kid")?;
    if claims.vc_doc().issuer.id() != issuer {
        return Err(Errors::security(
            "VCT token issuer & kid does not match",
            None,
        ));
    }
    info!("VC issuer & kid match");
    Ok(())
}

pub(in crate::services::verifier) fn validate_vc_id(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    info!("Validating VC id");
    let claims = jwt.claims();
    check_eq_opt(claims.jti(), &claims.vc_doc().id, "VCT jti and vc id")
}

pub(in crate::services::verifier) fn validate_vc_sub(jwt: &Verified<Jwt<VcPayload>>, holder_did: &Did) -> Outcome<()> {
    info!("Validating VC subject");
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
                None,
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
            None,
        ));
    }
    info!("VC subject & holder match");
    Ok(())
}

/// How a credential is tied to whoever presents it.
pub enum Binding {
    /// Its subject is the holder.
    Subject,
    /// The holder issued it: the described participant is the issuing one (CD 4.0.0 PA1.1).
    Issuer,
    /// Its subject is its own node (`…#cs`); a legal person of the holder has to point to it.
    Linked(String),
}

/// A verified credential of a presentation, and how it is tied to the holder.
pub struct PresentedVc {
    pub vc: Verified<Jwt<VcPayload>>,
    pub binding: Binding,
}

impl PresentedVc {
    pub fn types(&self) -> Vec<String> {
        self.vc.claims().vc_doc().r#type.as_slice().to_vec()
    }

    pub(super) fn is(&self, wanted: &[VcType]) -> bool {
        self.types().iter().any(|t| {
            let Ok(t) = VcType::from_str(t);
            wanted.contains(&t)
        })
    }
}


/// One credential of a presentation: signature, issuer, id, dates, whose it is and its status.
pub async fn verify_vc(vc_token: &str, holder_did: &Did) -> Outcome<PresentedVc> {
    info!("Verifying vc");
    let vc = Jwt::<VcPayload>::parse(vc_token)?;
    let vc = Verifier::verify_enveloped(vc, None).await?;
    validate_vc_issuer(&vc)?;
    validate_vc_id(&vc)?;
    // TODO: trusted-issuer list once available (DCQL trusted_authorities)
    validate_valid_from(&vc)?;
    validate_valid_until(&vc)?;
    let checked = validate_vc_binding(vc, holder_did)?;
    VcStatusCheck::check(&checked.vc).await?;
    info!("VC verification successful");
    Ok(checked)
}

/// Whose the credential is: its subject is the holder, the holder issued it (only a legal person or
/// the Gaia-X terms), or it is a registration number or label whose own subject a legal person has
/// to link (`check_bindings`).
pub(in crate::services::verifier) fn validate_vc_binding(jwt: Verified<Jwt<VcPayload>>, holder_did: &Did) -> Outcome<PresentedVc> {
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
        return Ok(PresentedVc { vc: jwt, binding: Binding::Subject });
    }
    check_eq_opt(jwt.claims().sub(), &subject, "VCT sub & credentialSubject")?;
    let binding = if jwt.kid()?.did().id() == holder_did.id() {
        Binding::Issuer
    } else {
        Binding::Linked(subject)
    };
    let vc = PresentedVc { vc: jwt, binding };
    if matches!(vc.binding, Binding::Issuer) && !vc.is(&SELF_ISSUED_TYPES) {
        return Err(Errors::security(
            "VC issued by its own holder: only a legal person or the Gaia-X terms may be",
            None,
        ));
    }
    if matches!(vc.binding, Binding::Linked(_)) && !vc.is(&LINKED_TYPES) {
        return Err(Errors::security("VC credentialSubject does not match holder", None));
    }
    info!("VC bound to the holder");
    Ok(vc)
}

pub(in crate::services::verifier) fn validate_valid_from(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    info!("Validating issuance date");
    let claims = jwt.claims();
    if let Some(nbf) = claims.nbf() {
        is_active(nbf).map_err(|_| Rejection::NotYetValid.error("nbf"))?;
    }
    if let Some(iat) = claims.iat() {
        is_active(iat).map_err(|_| Rejection::NotYetValid.error("iat"))?;
    }
    if let Some(valid_from) = claims.vc_doc().valid_from {
        if valid_from > Utc::now() {
            return Err(Rejection::NotYetValid.error("validFrom"));
        }
        info!("VC has started its validity period");
    }
    Ok(())
}

pub(in crate::services::verifier) fn validate_valid_until(jwt: &Verified<Jwt<VcPayload>>) -> Outcome<()> {
    info!("Validating expiration date");
    let claims = jwt.claims();
    if let Some(exp) = claims.exp() {
        has_expired(exp).map_err(|_| Rejection::Expired.error("exp"))?;
    }
    if let Some(valid_until) = claims.vc_doc().valid_until {
        if Utc::now() > valid_until {
            return Err(Rejection::Expired.error("validUntil"));
        }
        info!("VC has not expired yet");
    }
    Ok(())
}

pub(in crate::services::verifier) fn check_eq_opt(actual: Option<&str>, expected: &str, ctx: &str) -> Outcome<()> {
    if let Some(a) = actual {
        if a != expected {
            return Err(Errors::security(format!("{ctx} does not match"), None));
        }
        info!("{ctx} match");
    }
    Ok(())
}
