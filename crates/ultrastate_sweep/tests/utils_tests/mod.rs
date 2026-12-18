// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Models shared by the tests.

#[cfg(test)]
pub mod bits_world;
#[cfg(test)]
pub mod chores_world;
#[cfg(test)]
pub mod counted;
#[cfg(test)]
pub mod dgraph;
#[cfg(test)]
pub mod diagonal_grid;
#[cfg(test)]
pub mod fair_lassos;
#[cfg(test)]
pub mod fn_model;
#[cfg(test)]
pub mod graph_world;
#[cfg(test)]
pub mod grid;
#[cfg(test)]
pub mod ladder;
#[cfg(test)]
pub mod ledger_world;
#[cfg(test)]
pub mod linear_equation;
#[cfg(test)]
pub mod livelock;
#[cfg(test)]
pub mod panicker;
#[cfg(test)]
pub mod ping_pong;
#[cfg(test)]
pub mod program_world;
#[cfg(test)]
#[path = "../../../ultrastate_reads/tests/utils_tests/refused_errors.rs"]
pub mod refused_errors;
#[cfg(test)]
pub mod steady_world;
#[cfg(test)]
pub mod tiny_graph;
#[cfg(test)]
pub mod toy_world;
#[cfg(test)]
pub mod tree;
#[cfg(test)]
pub mod unbounded;
