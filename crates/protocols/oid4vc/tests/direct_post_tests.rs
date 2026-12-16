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

use ymir_oid4vc::errors::{AuthorizationError, AuthorizationErrorCode};
use ymir_oid4vc::verification::{DirectPostPayload, DirectPostResponse};

/// Both answers of a wallet arrive as a form; the variant comes from the fields.
#[test]
fn reads_a_presentation_or_a_refusal_from_the_form() {
    let presented: DirectPostPayload =
        serde_urlencoded::from_str("vp_token=jwt&state=s-1").unwrap();
    assert_eq!(presented.vp_token(), Some("jwt"));
    assert!(presented.refusal().is_none());

    let refused: DirectPostPayload =
        serde_urlencoded::from_str("error=access_denied&error_description=no+credential&state=s-1")
            .unwrap();
    assert_eq!(refused.vp_token(), None);
    assert!(refused.refusal().is_some());
    assert!(matches!(
        refused,
        DirectPostPayload::Refusal {
            error: AuthorizationErrorCode::AccessDenied,
            ..
        }
    ));

    let bare: DirectPostPayload = serde_urlencoded::from_str("error=access_denied").unwrap();
    let error = bare.refusal().unwrap();
    assert_eq!(
        error.downcast::<AuthorizationError>().unwrap().code,
        AuthorizationErrorCode::AccessDenied
    );
}

/// Without a redirect the body is an empty object, as the spec allows.
#[test]
fn serializes_with_or_without_redirect() {
    let none = serde_json::to_string(&DirectPostResponse::new(None)).unwrap();
    assert_eq!(none, "{}");
    let some = serde_json::to_string(&DirectPostResponse::new(Some("https://x/cb".into())));
    assert_eq!(some.unwrap(), r#"{"redirect_uri":"https://x/cb"}"#);
}
