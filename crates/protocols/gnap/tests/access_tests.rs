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

//! What a DSP call needs from a token, and which grants give it.

use ymir_gnap::grant_request::access::{AccessNeed, ResourceAccess, dsp_base, location_matches};

const BASE: &str = "https://provider.test/api/v1/dsp";

fn need(path: &str, dataset: Option<&str>, answering: bool) -> AccessNeed {
    AccessNeed::of_call(&format!("{BASE}{path}"), dataset, answering)
}

#[test]
fn the_need_comes_from_the_call() {
    let base = BASE.to_string();
    for (path, dataset, answering, expected) in [
        (
            "/catalog/request",
            None,
            false,
            AccessNeed::Catalog { base: base.clone() },
        ),
        (
            "/catalog/datasets/urn:d",
            Some("urn:d"),
            false,
            AccessNeed::Dataset {
                base: base.clone(),
                id: "urn:d".to_string(),
            },
        ),
        (
            "/negotiations/urn:1/events",
            None,
            false,
            AccessNeed::Process { base: base.clone() },
        ),
        (
            "/negotiations/urn:1/agreement",
            None,
            true,
            AccessNeed::Callback { base: base.clone() },
        ),
        (
            "/negotiations/offers",
            None,
            false,
            AccessNeed::Offer { base: base.clone() },
        ),
    ] {
        assert_eq!(need(path, dataset, answering), expected, "{path}");
    }
}

/// Otherwise the client would ask for a grant, get it, and still not be able to call.
#[test]
fn what_is_asked_for_covers_the_need() {
    for need in [
        need("/catalog/request", None, false),
        need("/catalog/datasets/urn:d", Some("urn:d"), false),
        need("/transfers/urn:1/start", None, false),
        need("/transfers/urn:1/start", None, true),
        need("/negotiations/offers", None, false),
    ] {
        assert!(need.covered_by(&need.to_request()), "{need:?}");
        assert!(!need.covered_by(&[]), "{need:?}");
    }
}

#[test]
fn a_dataset_is_covered_only_by_its_id() {
    let need = need("/catalog/datasets/urn:d", Some("urn:d"), false);
    assert!(need.covered_by(&[ResourceAccess::dataset("urn:d")]));
    for other in [
        ResourceAccess::dataset("urn:other"),
        ResourceAccess::catalog(BASE),
        ResourceAccess::datasets_of(format!("{BASE}/catalog/datasets")),
        ResourceAccess::callback(BASE),
    ] {
        assert!(!need.covered_by(std::slice::from_ref(&other)), "{other:?}");
    }
}

#[test]
fn a_location_is_a_path_and_what_hangs_from_it() {
    let location = "https://provider.test/dsp/catalog/";
    for (url, inside) in [
        ("https://provider.test/dsp/catalog", true),
        ("https://provider.test/dsp/catalog/request", true),
        ("https://provider.test/dsp/catalogs", false),
        ("https://provider.test/dsp", false),
        // Only the paths are compared: a participant may be called by several hosts.
        ("http://127.0.0.1:1200/dsp/catalog", true),
    ] {
        assert_eq!(location_matches(location, url), inside, "{url}");
    }
}

#[test]
fn the_base_is_what_goes_before_the_operation() {
    for path in [
        "",
        "/",
        "/catalog/request",
        "/negotiations/urn:1/events",
        "/transfers/request",
    ] {
        assert_eq!(dsp_base(&format!("{BASE}{path}")), BASE, "{path}");
    }
}
