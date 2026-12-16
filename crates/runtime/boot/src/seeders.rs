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
use ymir_module_loader::{BootPhase, BootSeeder};

/// The boot seeders, each waiting for its phase.
pub(crate) struct Seeders {
    before_serve: Vec<Box<dyn BootSeeder>>,
    after_serve: Vec<Box<dyn BootSeeder>>,
}

impl Seeders {
    pub(crate) fn new(seeders: Vec<Box<dyn BootSeeder>>) -> Self {
        let mut all = Self {
            before_serve: Vec::new(),
            after_serve: Vec::new(),
        };
        all.add(seeders);
        all
    }

    pub(crate) fn add(&mut self, seeders: Vec<Box<dyn BootSeeder>>) {
        for seeder in seeders {
            match seeder.phase() {
                BootPhase::BeforeServe => self.before_serve.push(seeder),
                BootPhase::AfterServe => self.after_serve.push(seeder),
            }
        }
    }

    /// Runs the ones waiting to go before the servers listen; they do not run again.
    pub(crate) async fn run_before_serve(&mut self) -> Outcome<()> {
        run(std::mem::take(&mut self.before_serve)).await
    }

    pub(crate) async fn run_after_serve(self) -> Outcome<()> {
        run(self.after_serve).await
    }
}

async fn run(seeders: Vec<Box<dyn BootSeeder>>) -> Outcome<()> {
    for seeder in seeders {
        tracing::info!(seeder = seeder.name(), "Running boot seeder");
        seeder.seed().await?;
    }
    Ok(())
}
