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

//! The in-memory map: what expires, and what goes when it is full.

use std::thread::sleep;
use std::time::Duration;

use ymir_cache::TtlMap;

const LONG: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_millis(20);

#[test]
fn an_entry_goes_when_its_time_is_over() {
    let map = TtlMap::new(LONG, 10);
    map.insert("stays", 1);
    map.insert_for("goes", 2, SHORT);
    assert_eq!((map.get("stays"), map.get("goes")), (Some(1), Some(2)));
    sleep(SHORT * 2);
    assert_eq!((map.get("stays"), map.get("goes")), (Some(1), None));
}

/// Whoever keeps used values counts on this: it says whether there was one.
#[test]
fn it_gives_back_what_was_there_only_if_alive() {
    let map = TtlMap::new(LONG, 10);
    assert_eq!(map.insert("k", 1), None);
    assert_eq!(map.insert_for("k", 2, SHORT), Some(1));
    sleep(SHORT * 2);
    assert_eq!(map.insert_for("k", 3, SHORT), None);
    sleep(SHORT * 2);
    assert_eq!(map.remove("k"), None);
}

#[test]
fn it_is_removed_once() {
    let map = TtlMap::new(LONG, 10);
    map.insert("k", 1);
    assert_eq!((map.remove("k"), map.remove("k")), (Some(1), None));
}

#[test]
fn when_full_the_first_to_expire_goes() {
    let map = TtlMap::new(LONG, 2);
    map.insert_for("later", 1, LONG * 2);
    map.insert("sooner", 2);
    // Writing again one that is there takes nobody's place.
    map.insert_for("later", 3, LONG * 2);
    assert_eq!(map.get("sooner"), Some(2));

    map.insert("new", 4);
    assert_eq!(map.get("sooner"), None);
    assert_eq!((map.get("later"), map.get("new")), (Some(3), Some(4)));
}
