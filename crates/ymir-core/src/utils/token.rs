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

use crate::errors::{Errors, Outcome};
use crate::utils::encode_url_safe_no_pad;
use chrono::Utc;
use rand::Rng;
use sha2::{Digest, Sha256};

const CLOCK_SKEW_LEEWAY: i64 = 30;

// ===== Opaque tokens =============================================================================

/// A random 256-bit token, base64url without padding.
pub fn create_opaque_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill(&mut bytes);
    encode_url_safe_no_pad(bytes)
}

pub fn hash_token(token: &str) -> String {
    encode_url_safe_no_pad(Sha256::digest(token.as_bytes()))
}

// ===== Token times ===============================================================================

/// Fails with forbidden if `iat` is in the future, allowing for clock skew.
pub fn ensure_active(iat: i64) -> Outcome<()> {
    let now = Utc::now().timestamp();
    if now + CLOCK_SKEW_LEEWAY >= iat {
        Ok(())
    } else {
        Err(Errors::forbidden("Token is not yet valid"))
    }
}

/// Fails with forbidden if `exp` has passed, allowing for clock skew.
pub fn ensure_not_expired(exp: i64) -> Outcome<()> {
    let now = Utc::now().timestamp();
    if now - CLOCK_SKEW_LEEWAY <= exp {
        Ok(())
    } else {
        Err(Errors::forbidden("Token has expired"))
    }
}
