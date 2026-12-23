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

//! The bits of a status list (W3C Bitstring Status List).

use std::io::Write;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use flate2::Compression;
use flate2::write::GzEncoder;
use ymir_vc::status::{Bitstring, BitstringStatusListEntry, MIN_STATUS_LIST_BITS, StatusPurpose};

/// The bytes of a list as they are published.
fn encoded(bytes: &[u8]) -> String {
    let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
    gzip.write_all(bytes).unwrap();
    format!("u{}", URL_SAFE_NO_PAD.encode(gzip.finish().unwrap()))
}

/// The empty list of its example.
#[test]
fn it_reads_the_list_of_the_specification() {
    let empty = "uH4sIAAAAAAAAA-3BMQEAAADCoPVPbQwfoAAAAAAAAAAAAAAAAAAAAIC3AYbSVKsAQAAA";
    let list = Bitstring::decode(empty).unwrap();
    assert_eq!(list.len(), MIN_STATUS_LIST_BITS);
    assert!((0..list.len()).all(|place| !list.get(place).unwrap()));
}

/// Bit 0 is the most significant one of the first byte: in another order, others would be revoked.
#[test]
fn the_first_place_is_the_highest_bit() {
    let mut bytes = [0; MIN_STATUS_LIST_BITS / 8];
    (bytes[0], bytes[1]) = (0b1000_0000, 0b0100_0000);
    let list = Bitstring::decode(&encoded(&bytes)).unwrap();
    let marked: Vec<_> = (0..16).filter(|p| list.get(*p).unwrap()).collect();
    assert_eq!(marked, [0, 9]);
}

#[test]
fn a_mark_is_only_of_its_place() {
    let mut list = Bitstring::new(0);
    for place in [0, 9, MIN_STATUS_LIST_BITS - 1] {
        list.set(place, true).unwrap();
    }
    list.set(9, false).unwrap();
    let read = Bitstring::decode(&list.encode().unwrap()).unwrap();
    assert_eq!(read, list);
    let marked: Vec<_> = (0..read.len()).filter(|p| read.get(*p).unwrap()).collect();
    assert_eq!(marked, [0, MIN_STATUS_LIST_BITS - 1]);
}

#[test]
fn a_place_out_of_the_list_is_an_error() {
    let mut list = Bitstring::new(MIN_STATUS_LIST_BITS);
    assert!(list.get(MIN_STATUS_LIST_BITS).is_err());
    assert!(list.set(MIN_STATUS_LIST_BITS, true).is_err());
}

#[test]
fn what_is_not_a_list_is_refused() {
    for encoded in ["", "u", "z123", "u%%%", "uAAAA"] {
        assert!(Bitstring::decode(encoded).is_err(), "{encoded}");
    }
}

/// A short list would tell whose credential it is (§2.1).
#[test]
fn a_list_shorter_than_the_minimum_is_refused() {
    let short = [0; MIN_STATUS_LIST_BITS / 8 - 1];
    let refused = Bitstring::decode(&encoded(&short)).unwrap_err();
    assert!(refused.reason().contains("shorter than 131072 bits"));
}

#[test]
fn an_entry_points_to_its_place() {
    let list = "https://issuer.test/status/1";
    let mut entry = BitstringStatusListEntry::new(list, StatusPurpose::Revocation, 42);
    assert_eq!(entry.index().unwrap(), 42);
    // It is a string in the specification, so it can be anything.
    for wrong in ["-1", "4.2", "many"] {
        entry.status_list_index = wrong.to_string();
        assert!(entry.index().is_err(), "{wrong}");
    }
}
