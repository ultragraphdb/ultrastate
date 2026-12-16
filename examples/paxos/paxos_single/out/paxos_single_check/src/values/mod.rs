// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 27641405a0a31cb7d482c8ec44e5bcf8445cd9543839cbf700076b99a0ee344f

//! Every value of each type of `paxos_single` with at most 2^16 values that this crate can build,
//! and α checked over them and against `InitNode`.

mod ballot_decree_set;
mod combine;
mod event;
mod local_event;
mod message;
mod status;
mod vote_slot;

use paxos_single::{init_node, Int};
use ultrastate_tla::Oracle;

use self::combine::{arrays, options, subsets};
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
    vote_slot::check(&mut alpha, oracle);
    local_event::check(&mut alpha, oracle);
    message::check(&mut alpha, oracle);
    event::check(&mut alpha, oracle);
    ballot_decree_set::check(&mut alpha, oracle);
    alpha.values(
        oracle,
        ("[VoteSlot; 3]", None),
        1000,
        &arrays::<_, 3>(vote_slot::values()),
    );
    alpha.values(
        oracle,
        ("Option<Message>", None),
        205,
        &options(message::values()),
    );
    alpha.values(
        oracle,
        ("[BallotDecreeSet; 3]", None),
        4096,
        &arrays::<_, 3>(ballot_decree_set::values()),
    );
    skipped(&mut alpha);
    alpha
}

/// The types not enumerated, each with the reason.
fn skipped(alpha: &mut AlphaCheck) {
    alpha.skip("Node", "more than 2^16 values");
    alpha.skip("NodeOut", "more than 2^16 values");
    alpha.skip("MessageSet", "more than 2^16 values");
    alpha.skip("SynodCluster", "more than 2^16 values");
    alpha.skip("[Node; 3]", "more than 2^16 values");
}
