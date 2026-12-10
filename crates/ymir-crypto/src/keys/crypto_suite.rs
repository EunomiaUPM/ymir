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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use ymir_core::impl_str_enum;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cryptosuite {
    // EdDSA — vc-di-eddsa
    EddsaRdfc2022,
    EddsaJcs2022,

    // ECDSA — vc-di-ecdsa
    EcdsaRdfc2019,
    EcdsaJcs2019,

    // BBS — vc-di-bbs (selective disclosure)
    BbsRdfc2023,

    // Legacy
    RsaSignature2018,

    // Catch-all
    Other(String),
}

impl_str_enum!(Cryptosuite {
    EddsaRdfc2022 => "eddsa-rdfc-2022",
    EddsaJcs2022 => "eddsa-jcs-2022",
    EcdsaRdfc2019 => "ecdsa-rdfc-2019",
    EcdsaJcs2019 => "ecdsa-jcs-2019",
    BbsRdfc2023 => "bbs-rdfc-2023",
    RsaSignature2018 => "RsaSignature2018",
});

