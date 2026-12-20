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

use ymir_core::errors::Outcome;

use super::HostAliases;
use crate::service::set_host_aliases;

static NONE: HostAliases = HostAliases::none();

/// Configs that carry the `host_aliases` section, and those that do without it (none, by default).
pub trait HostAliasesConfigTrait {
    fn host_aliases(&self) -> &HostAliases {
        &NONE
    }

    /// Makes the process-wide pools call those hosts by their alias. Once, and the boot does it:
    /// fails if a pool is already in use, since it would not see them.
    fn apply_host_aliases(&self) -> Outcome<()> {
        set_host_aliases(self.host_aliases().clone())
    }
}
