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

//! The three layers of a config: its defaults, then the YAML file, then the environment.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::errors::{Errors, Outcome};
use crate::utils::read;

use super::ConfigErrors;

/// Separates the levels in a variable name: `PREFIX__API__VERSION` is `api.version`.
const LEVEL: &str = "__";

/// Defaults of `T`, then `file`, then the `PREFIX__…` variables of `vars`, each over the one before.
pub(crate) fn layered<T>(
    file: Option<&str>,
    prefix: &str,
    vars: impl IntoIterator<Item = (String, String)>,
) -> Outcome<T>
where
    T: Default + Serialize + DeserializeOwned,
{
    let mut tree = to_tree(&T::default())?;
    if let Some(file) = file {
        let yaml: Value = serde_norway::from_str(&read(file)?).map_err(|e| {
            Errors::parse(format!("Unable to parse config file {file}")).with_source(e)
        })?;
        if !yaml.is_null() {
            merge(&mut tree, yaml);
        }
    }
    let applied = apply_env(&mut tree, prefix, vars);
    // Through YAML text, so that a plain `8080` also fills a `String` field.
    let text = serde_norway::to_string(&tree)
        .map_err(|e| Errors::parse("Unable to write the merged config").with_source(e))?;
    let config: T = serde_norway::from_str(&text)
        .map_err(|e| Errors::parse("Invalid config").with_source(e))?;
    check_used(&to_tree(&config)?, &applied)?;
    Ok(config)
}

fn to_tree(value: &impl Serialize) -> Outcome<Value> {
    serde_json::to_value(value)
        .map_err(|e| Errors::parse("Unable to serialize the config").with_source(e))
}

/// Objects merge key by key; anything else in `top` replaces what `base` had.
fn merge(base: &mut Value, top: Value) {
    match (base, top) {
        (Value::Object(base), Value::Object(top)) => {
            for (key, value) in top {
                match base.get_mut(&key) {
                    Some(slot) => merge(slot, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base, top) => *base = top,
    }
}

/// Sets each `PREFIX__A__B` variable at `a.b`; returns each variable with its path.
fn apply_env(
    tree: &mut Value,
    prefix: &str,
    vars: impl IntoIterator<Item = (String, String)>,
) -> Vec<(String, Vec<String>)> {
    let head = format!("{prefix}{LEVEL}");
    let mut applied = Vec::new();
    for (name, raw) in vars {
        let Some(path) = name.strip_prefix(&head) else {
            continue;
        };
        let keys: Vec<String> = path.split(LEVEL).map(str::to_lowercase).collect();
        let slot = slot(tree, &keys);
        *slot = typed(slot, &raw);
        applied.push((name, keys));
    }
    applied
}

/// The value at `keys`, making the objects that are missing on the way.
fn slot<'a>(tree: &'a mut Value, keys: &[String]) -> &'a mut Value {
    keys.iter().fold(tree, |node, key| {
        if !node.is_object() {
            *node = Value::Object(Map::new());
        }
        match node {
            Value::Object(map) => map.entry(key.as_str()).or_insert(Value::Null),
            _ => unreachable!("made an object above"),
        }
    })
}

/// Text where the default is text; otherwise read as YAML (`8080`, `true`, `[a, b]`).
fn typed(current: &Value, raw: &str) -> Value {
    if current.is_string() {
        return Value::String(raw.to_string());
    }
    serde_norway::from_str(raw).unwrap_or_else(|_| Value::String(raw.to_string()))
}

/// Fails on a variable that did not end up in the config, because it has no such key.
fn check_used(config: &Value, applied: &[(String, Vec<String>)]) -> Outcome<()> {
    for (name, keys) in applied {
        if keys
            .iter()
            .try_fold(config, |node, key| node.get(key))
            .is_none()
        {
            return Err(Errors::env_var(format!(
                "{name}: the config has no `{}`",
                keys.join(".")
            )));
        }
    }
    Ok(())
}
