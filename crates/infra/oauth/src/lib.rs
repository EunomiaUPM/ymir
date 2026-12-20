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

//! Who the caller is and what it may touch: the token validators, the HTTP middleware that puts
//! the caller's `UserInfo` in the request, the consoles' session, record ownership and,
//! with `grpc`, [`GrpcAuth`].

pub mod config;
#[cfg(feature = "grpc")]
mod grpc;
mod middleware;
mod ownership;
mod session;
pub mod token_validator;

#[cfg(feature = "grpc")]
pub use grpc::GrpcAuth;
pub use middleware::OauthHttpMiddleware;
pub use ownership::{OwnedTrait, Owner, OwnerScope, OwnershipTrait, acting_as};
pub use session::{SessionRouter, SessionRoutes};
