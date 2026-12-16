// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 c3c3d3caf15c79f714f5f4819ca9f2cf54f471021779f3c3ebd90064f46740d8

//! Every value of each type of `paxos_multi` with at most 2^16 values that this crate can build,
//! and α checked over them and against `InitNode`.

mod ballot_decree_set;
mod combine;
mod event;
mod local_event;
mod message;
mod status;
mod vote;

use paxos_multi::{init_node, Int};
use ultrastate_tla::Oracle;

use self::combine::{arrays, subsets};
use crate::AlphaCheck;

/// α checked against `InitNode` for each node id and over every value of each type with at most
/// 2^16 values this crate can build, with the types it does not enumerate and why.
pub(crate) fn alpha_check(oracle: &Oracle) -> AlphaCheck {
    let mut alpha = AlphaCheck::default();
    alpha.init_nodes(oracle, 0..3, init_node);
    alpha.values(oracle, ("bool", None), 2, &[false, true]);
    alpha.values(oracle, ("Int", None), 4, &(-1..=2).collect::<Vec<Int>>());
    alpha.values(oracle, ("Set", None), 8, &subsets(0..=2));
    status::check(&mut alpha, oracle);
    vote::check(&mut alpha, oracle);
    local_event::check(&mut alpha, oracle);
    message::check(&mut alpha, oracle);
    event::check(&mut alpha, oracle);
    ballot_decree_set::check(&mut alpha, oracle);
    alpha.values(oracle, ("[Int; 2]", None), 9, &arrays::<_, 2>(-1..=1));
    alpha.values(
        oracle,
        ("[Vote; 2]", None),
        81,
        &arrays::<_, 2>(vote::values()),
    );
    alpha.values(
        oracle,
        ("[Set; 2]", None),
        64,
        &arrays::<_, 2>(subsets(0..=2)),
    );
    alpha.values(
        oracle,
        ("[BallotDecreeSet; 2]", None),
        256,
        &arrays::<_, 2>(ballot_decree_set::values()),
    );
    skipped(&mut alpha);
    alpha
}

/// The types not enumerated, each with the reason.
fn skipped(alpha: &mut AlphaCheck) {
    alpha.skip("Node", "more than 2^16 values");
    alpha.skip("MessageSeq3", "more than 2^16 values");
    alpha.skip("NodeOut", "more than 2^16 values");
    alpha.skip("MessageSet", "more than 2^16 values");
    alpha.skip("ParliamentCluster", "more than 2^16 values");
    alpha.skip("[Node; 3]", "more than 2^16 values");
    alpha.skip("[[BallotDecreeSet; 2]; 3]", "more than 2^16 values");
}
