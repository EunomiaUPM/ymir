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

//! The ownership rules and the query scopes.

use serde_json::Map;
use ymir_core::types::access::Visibility;

use ymir_core::types::access::{RolePath, SYSTEM_USER_ID, UserInfo};
use ymir_oauth::{OwnerScope, OwnershipTrait};

fn role(path: &str) -> RolePath {
    path.parse().unwrap()
}

fn ana() -> UserInfo {
    UserInfo::new("ana", None, role("/admin/upm"), Map::new())
}

#[test]
fn a_user_acts_on_its_own_and_below_not_on_its_peers() {
    assert!(ana().acts_on("ana", &role("/admin/upm")));
    assert!(ana().acts_on("bea", &role("/admin/upm/dit")));
    assert!(!ana().acts_on("bea", &role("/admin/upm")));
    assert!(!ana().acts_on("bea", &role("/admin/uc3m")));
}

#[test]
fn records_nobody_created_are_acted_on_by_their_role() {
    assert!(ana().acts_on(SYSTEM_USER_ID, &role("/admin/upm")));
    assert!(ana().acts_on(SYSTEM_USER_ID, &role("/admin/upm/dit")));
    assert!(!ana().acts_on(SYSTEM_USER_ID, &role("/admin")));
    assert!(UserInfo::system().acts_on(SYSTEM_USER_ID, &role("/admin")));
}

#[test]
fn scopes_admit_like_the_rules() {
    let acting = OwnerScope::acting(&ana());
    let seeing = OwnerScope::seeing(&ana());
    let theirs = role("/admin/uc3m");
    assert!(!acting.admits("bea", &theirs, &Visibility::Public));
    assert!(seeing.admits("bea", &theirs, &Visibility::Public));
    assert!(!seeing.admits("bea", &theirs, &Visibility::Private));
    assert!(acting.admits(SYSTEM_USER_ID, &role("/admin/upm"), &Visibility::Private));
    assert_eq!(OwnerScope::acting(&UserInfo::system()), OwnerScope::All);
    assert!(OwnerScope::owned_by("ana").admits("ana", &theirs, &Visibility::Private));
    assert!(!OwnerScope::owned_by("ana").admits("bea", &theirs, &Visibility::Public));
}
