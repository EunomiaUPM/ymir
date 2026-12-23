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

//! What a service said when it refused a request, whoever wrote it.

use ymir_client::refusal_text;

#[test]
fn it_is_found_in_the_shape_of_each_service() {
    for (body, expected) in [
        // ymir: without `details`, its message.
        (r#"{"message":"m","details":"d"}"#, Some("d")),
        (r#"{"message":"m","details":null}"#, Some("m")),
        // OAuth and OpenID4VC.
        (r#"{"error":"e","error_description":"d"}"#, Some("d")),
        (r#"{"error":"e"}"#, Some("e")),
        // Google and others: an object.
        (r#"{"error":{"message":"n"}}"#, Some("n")),
        (
            r#"{"message":"m","errors":["a",{"message":"b"}]}"#,
            Some("m: a; b"),
        ),
        (r#"{"errors":["a"]}"#, Some("a")),
        ("{}", None),
        ("[1]", None),
        ("<html>", None),
    ] {
        assert_eq!(refusal_text(body).as_deref(), expected, "{body}");
    }
}
