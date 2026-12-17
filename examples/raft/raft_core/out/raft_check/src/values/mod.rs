// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 bfd38015e1dc95a021b23c8b9b68a3acf187299d3c3af615d5bd2449cf416c2f

//! Every value of each type of `raft` with at most 2^16 values that this crate can build, and α
//! checked over them and against `InitNode`.

mod combine;
mod entry;
mod entry_seq1;
mod entry_seq2;
mod event;
mod index_term_term_value_set;
mod index_term_value_set;
mod local_event;
mod message;
mod role;
mod term_index_term_value_set;
mod term_server_set;

use raft::{init_node, Int};
use ultrastate_tla::Oracle;

use self::combine::{arrays, subsets};
use crate::AlphaCheck;

/// α checked against `InitNode` for each node id and over every value of each type with at most
/// 2^16 values this crate can build, with the types it does not enumerate and why.
pub(crate) fn alpha_check(oracle: &Oracle) -> AlphaCheck {
    let mut alpha = AlphaCheck::default();
    alpha.init_nodes(oracle, 0..3, init_node);
    alpha.values(oracle, ("bool", None), 2, &[false, true]);
    alpha.values(oracle, ("Int", None), 5, &(-1..=3).collect::<Vec<Int>>());
    alpha.values(oracle, ("Set", None), 8, &subsets(0..=2));
    entry::check(&mut alpha, oracle);
    entry_seq2::check(&mut alpha, oracle);
    role::check(&mut alpha, oracle);
    local_event::check(&mut alpha, oracle);
    entry_seq1::check(&mut alpha, oracle);
    message::check(&mut alpha, oracle);
    event::check(&mut alpha, oracle);
    term_server_set::check(&mut alpha, oracle);
    term_index_term_value_set::check(&mut alpha, oracle);
    index_term_term_value_set::check(&mut alpha, oracle);
    index_term_value_set::check(&mut alpha, oracle);
    alpha.values(oracle, ("[Int; 3]", None), 27, &arrays::<_, 3>(1..=3));
    alpha.values(oracle, ("[Int; 3]", None), 27, &arrays::<_, 3>(0..=2));
    skipped(&mut alpha);
    alpha
}

/// The types not enumerated, each with the reason.
fn skipped(alpha: &mut AlphaCheck) {
    alpha.skip("Node", "more than 2^16 values");
    alpha.skip("MessageSeq2", "more than 2^16 values");
    alpha.skip("NodeOut", "more than 2^16 values");
    alpha.skip("MessageSet", "more than 2^16 values");
    alpha.skip("RaftCluster", "more than 2^16 values");
    alpha.skip("[Node; 3]", "more than 2^16 values");
}
