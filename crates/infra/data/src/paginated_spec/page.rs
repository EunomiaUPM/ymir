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

//! The page a list endpoint receives, and its translation into a database listing.

use std::fmt::Display;
use std::str::FromStr;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use ymir_core::errors::{BadFormat, Errors, Outcome};

use crate::{Keyset, ListPage, ListSort};

use super::{Cursor, Sort};

/// Page size when the client sets none.
pub const DEFAULT_PAGE_LIMIT: u32 = 20;

/// Largest page size served.
pub const MAX_PAGE_LIMIT: u32 = 100;

/// Page size plus where to resume: a `cursor`, or else a 1-based `page` index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    #[serde(default = "default_limit", deserialize_with = "from_str_or_value")]
    pub limit: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "opt_from_str_or_value"
    )]
    pub page: Option<u32>,
}

fn default_limit() -> u32 {
    DEFAULT_PAGE_LIMIT
}

impl Default for Page {
    fn default() -> Self {
        Self::new(DEFAULT_PAGE_LIMIT, None)
    }
}

impl Page {
    pub fn new(limit: u32, cursor: Option<String>) -> Self {
        Self {
            limit,
            cursor,
            page: None,
        }
    }

    /// Copy with the limit clamped to `1..=MAX_PAGE_LIMIT`.
    pub fn clamped(&self) -> Self {
        Self {
            limit: self.limit.clamp(1, MAX_PAGE_LIMIT),
            ..self.clone()
        }
    }

    /// Fails on a zero limit or a malformed cursor.
    pub fn validate(&self) -> Outcome<()> {
        if self.limit == 0 {
            return Err(Errors::format(
                BadFormat::Received,
                "page limit must be strictly positive",
            ));
        }
        self.keyset().map(|_| ())
    }

    /// The database listing for `sort`.
    pub fn list_page(&self, sort: &Sort) -> Outcome<ListPage> {
        Ok(ListPage {
            sort: *sort.pick(&ListSort::Created, &ListSort::Updated),
            direction: sort.direction(),
            after: self.keyset()?,
            limit: u64::from(self.limit.clamp(1, MAX_PAGE_LIMIT)),
        })
    }

    /// The decoded cursor, if any.
    pub(crate) fn keyset(&self) -> Outcome<Option<Keyset>> {
        self.cursor.as_deref().map(Cursor::decode).transpose()
    }
}

/// The older limit and page-index pair; [`PaginationParams::to_page`] turns it into a [`Page`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PaginationParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "opt_from_str_or_value"
    )]
    pub limit: Option<u64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "opt_from_str_or_value"
    )]
    pub page: Option<u64>,
}

impl PaginationParams {
    pub fn new(limit: Option<u64>, page: Option<u64>) -> Self {
        Self { limit, page }
    }

    /// Page with the limit clamped, or the default one.
    pub fn to_page(&self) -> Page {
        let limit = self.limit.map_or(DEFAULT_PAGE_LIMIT, |l| {
            l.clamp(1, u64::from(MAX_PAGE_LIMIT)) as u32
        });
        Page {
            limit,
            cursor: None,
            page: self.page.map(|p| p as u32),
        }
    }
}

/// A value as itself or as its text, as query strings send it.
#[derive(Deserialize)]
#[serde(untagged)]
enum ValueOrText<T> {
    Value(T),
    Text(String),
}

/// Reads `T` from a JSON value or from text parsed with `FromStr` (`"20"`, `"true"`).
pub fn from_str_or_value<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + FromStr,
    T::Err: Display,
{
    match ValueOrText::<T>::deserialize(deserializer)? {
        ValueOrText::Value(value) => Ok(value),
        ValueOrText::Text(text) => text.parse().map_err(de::Error::custom),
    }
}

/// Like [`from_str_or_value`]; null, a missing field or empty text read as `None`.
pub fn opt_from_str_or_value<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + FromStr,
    T::Err: Display,
{
    match Option::<ValueOrText<T>>::deserialize(deserializer)? {
        None => Ok(None),
        Some(ValueOrText::Value(value)) => Ok(Some(value)),
        Some(ValueOrText::Text(text)) if text.is_empty() => Ok(None),
        Some(ValueOrText::Text(text)) => text.parse().map(Some).map_err(de::Error::custom),
    }
}
