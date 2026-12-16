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

//! `LIKE` patterns with the user's text taken literally.

use sea_orm::sea_query::LikeExpr;
use ymir_core::types::access::RolePath;

/// Builds escaped `LIKE` patterns.
pub struct Like;

impl Like {
    /// Matches `text` anywhere.
    pub fn contains(text: &str) -> LikeExpr {
        LikeExpr::new(format!("%{}%", Self::escape(text))).escape('\\')
    }

    /// Matches what starts with `prefix`.
    pub fn starts_with(prefix: &str) -> LikeExpr {
        LikeExpr::new(format!("{}%", Self::escape(prefix))).escape('\\')
    }

    /// Matches every role path strictly below `role`; never `role` itself.
    pub fn below(role: &RolePath) -> LikeExpr {
        LikeExpr::new(format!("{}/%", Self::escape(role.as_str()))).escape('\\')
    }

    fn escape(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    }
}
