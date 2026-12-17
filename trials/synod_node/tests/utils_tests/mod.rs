// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the levels share.

mod arrivals;
mod cluster_model;
mod cluster_run;
mod core_count;
mod core_model;
mod core_scenario;
mod crc64;
mod drive;
mod sim_node_io;

pub use arrivals::Arrivals;
pub use cluster_model::ClusterModel;
pub use cluster_run::ClusterRun;
pub use core_count::CoreCount;
pub use core_model::CoreModel;
pub use core_scenario::CoreScenario;
pub use crc64::seal;
pub use drive::{identity, settle, settle_store};
pub use sim_node_io::{Crash, Happened, SimNodeIo};

/// The threads of an exploration: one for each core.
pub fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}
