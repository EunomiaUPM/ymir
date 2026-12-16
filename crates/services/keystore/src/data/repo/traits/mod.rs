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

//! Repository traits.

mod parameter_repo_trait;
mod secret_metadata_repo_trait;
mod secret_repo_trait;

pub use parameter_repo_trait::ParameterRepoTrait;
pub use secret_metadata_repo_trait::SecretMetadataRepoTrait;
pub use secret_repo_trait::SecretRepoTrait;

#[cfg(feature = "mock")]
pub use parameter_repo_trait::MockParameterRepoTrait;
#[cfg(feature = "mock")]
pub use secret_metadata_repo_trait::MockSecretMetadataRepoTrait;
#[cfg(feature = "mock")]
pub use secret_repo_trait::MockSecretRepoTrait;
