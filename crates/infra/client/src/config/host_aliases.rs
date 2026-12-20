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

use std::borrow::Cow;
use std::collections::BTreeMap;

use reqwest::Url;
use serde::{Deserialize, Serialize};

use super::HostAliasesConfigTrait;

/// The `host_aliases` section: hosts called by another name. For development: from a container, the `127.0.0.1` that the
/// agents of the machine publish is the container itself, and `host.docker.internal`, the machine.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HostAliases(BTreeMap<String, String>);

impl HostAliases {
    pub(crate) const fn none() -> Self {
        Self(BTreeMap::new())
    }

    /// `url` with the alias of its host, if it has one; the rest stays as written.
    pub(crate) fn resolve<'a>(&self, url: &'a str) -> Cow<'a, str> {
        if self.0.is_empty() {
            return Cow::Borrowed(url);
        }
        let parsed = Url::parse(url).ok();
        let host = parsed.as_ref().and_then(Url::host_str);
        match host.and_then(|host| Some((host, self.0.get(host)?))) {
            Some((host, alias)) => {
                let (from, to) = (format!("://{host}"), format!("://{alias}"));
                Cow::Owned(url.replacen(&from, &to, 1))
            }
            None => Cow::Borrowed(url),
        }
    }
}

impl HostAliasesConfigTrait for HostAliases {
    fn host_aliases(&self) -> &HostAliases {
        self
    }
}
