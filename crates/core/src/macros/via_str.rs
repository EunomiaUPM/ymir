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

//! Serde and SeaORM for a type through its `Display` and `FromStr`, and both from one table for
//! open enums. The caller needs `serde`, and `sea_orm` for [`impl_seaorm_via_str!`].

/// Implements `Serialize` and `Deserialize` for a type through its `Display` and `FromStr`.
///
/// # Examples
/// ```rust
/// use std::fmt;
/// use std::str::FromStr;
/// use ymir_core::impl_serde_via_str;
///
/// struct Colour(String);
///
/// impl fmt::Display for Colour {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         f.write_str(&self.0)
///     }
/// }
///
/// impl FromStr for Colour {
///     type Err = std::convert::Infallible;
///     fn from_str(s: &str) -> Result<Self, Self::Err> {
///         Ok(Colour(s.to_string()))
///     }
/// }
///
/// impl_serde_via_str!(Colour);
///
/// let json = serde_json::to_string(&Colour("red".into())).unwrap();
/// assert_eq!(json, "\"red\"");
/// ```
#[macro_export]
macro_rules! impl_serde_via_str {
    ( $( $t:ty ),+ $(,)? ) => {
        $(
            impl ::serde::Serialize for $t {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: ::serde::Serializer,
                {
                    serializer.serialize_str(&self.to_string())
                }
            }

            impl<'de> ::serde::Deserialize<'de> for $t {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                where
                    D: ::serde::Deserializer<'de>,
                {
                    let s: String = ::serde::Deserialize::deserialize(deserializer)?;

                    // A bad string is a serde error, never a panic, whatever `FromStr::Err` is.
                    <$t as ::std::str::FromStr>::from_str(&s)
                        .map_err(::serde::de::Error::custom)
                }
            }
        )+
    };
}

/// `Display`, `FromStr` and serde for an enum with an `Other(String)` variant, from one table.
///
/// The first text of each variant is the one written; the rest are aliases it also reads. Unknown
/// text becomes `Other`, as received, so reading never fails. With `ignore_case`, the text is
/// compared in lowercase: write the table in lowercase.
///
/// # Examples
/// ```ignore
/// pub enum HashMethod { Sha256, Sha512, Other(String) }
///
/// impl_str_enum!(HashMethod, ignore_case {
///     Sha256 => "sha-256" | "sha256",
///     Sha512 => "sha-512" | "sha512",
/// });
/// ```
#[macro_export]
macro_rules! impl_str_enum {
    ($t:ident, ignore_case { $($table:tt)* }) => {
        $crate::impl_str_enum!(@impl $t, |s| ::std::borrow::Cow::Owned(s.to_ascii_lowercase()), { $($table)* });
    };
    ($t:ident { $($table:tt)* }) => {
        $crate::impl_str_enum!(@impl $t, |s| ::std::borrow::Cow::Borrowed(s), { $($table)* });
    };
    (@impl $t:ident, |$s:ident| $key:expr,
        { $( $variant:ident => $text:literal $(| $alias:literal)* ),+ $(,)? }) => {
        impl ::std::fmt::Display for $t {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(match self {
                    $( $t::$variant => $text, )+
                    $t::Other(s) => s.as_str(),
                })
            }
        }

        impl ::std::str::FromStr for $t {
            type Err = ::std::convert::Infallible;

            fn from_str($s: &str) -> Result<Self, Self::Err> {
                let key: ::std::borrow::Cow<'_, str> = $key;
                Ok(match &*key {
                    $( $text $(| $alias)* => $t::$variant, )+
                    _ => $t::Other($s.to_string()),
                })
            }
        }

        $crate::impl_serde_via_str!($t);
    };
}

/// Implements the SeaORM traits to store a type as a string column, through its `Display` and `FromStr`.
///
/// # Examples
/// ```ignore
/// impl_serde_via_str!(Kty);
/// impl_seaorm_via_str!(Kty, 32);
/// ```
#[macro_export]
macro_rules! impl_seaorm_via_str {
    ($t:ty, $max_len:expr) => {
        impl From<$t> for ::sea_orm::sea_query::Value {
            fn from(v: $t) -> Self {
                ::sea_orm::sea_query::Value::String(Some(Box::new(v.to_string())))
            }
        }

        impl ::sea_orm::TryGetable for $t {
            fn try_get_by<I: ::sea_orm::ColIdx>(
                res: &::sea_orm::QueryResult,
                idx: I,
            ) -> Result<Self, ::sea_orm::TryGetError> {
                let s = <String as ::sea_orm::TryGetable>::try_get_by(res, idx)?;
                <$t as ::std::str::FromStr>::from_str(&s).map_err(|e| {
                    ::sea_orm::TryGetError::DbErr(::sea_orm::DbErr::Type(format!("{:?}", e)))
                })
            }
        }

        impl ::sea_orm::sea_query::ValueType for $t {
            fn try_from(
                v: ::sea_orm::sea_query::Value,
            ) -> Result<Self, ::sea_orm::sea_query::ValueTypeErr> {
                match v {
                    ::sea_orm::sea_query::Value::String(Some(s)) => {
                        <$t as ::std::str::FromStr>::from_str(&s)
                            .map_err(|_| ::sea_orm::sea_query::ValueTypeErr)
                    }
                    _ => Err(::sea_orm::sea_query::ValueTypeErr),
                }
            }
            fn type_name() -> String {
                stringify!($t).to_owned()
            }
            fn array_type() -> ::sea_orm::sea_query::ArrayType {
                ::sea_orm::sea_query::ArrayType::String
            }
            fn column_type() -> ::sea_orm::sea_query::ColumnType {
                ::sea_orm::sea_query::ColumnType::String(::sea_orm::sea_query::StringLen::N(
                    $max_len,
                ))
            }
        }

        impl ::sea_orm::sea_query::Nullable for $t {
            fn null() -> ::sea_orm::sea_query::Value {
                ::sea_orm::sea_query::Value::String(None)
            }
        }
    };
}
