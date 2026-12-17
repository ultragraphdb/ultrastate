// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 970749db1858cd7304aaf10b7d74e7f597e000baa316c89eb43b5f0279569428

//! Every value of each type of `raft_reads` with at most 2^16 values that this crate can build, and
//! α checked over them and against `InitNode`.

mod combine;
mod event;
mod local_event;
mod message;
mod message_seq2;
mod node;
mod server_term_read_set;

use raft_reads::{init_node, Int};
use ultrastate_tla::Oracle;

use self::combine::subsets;
use crate::AlphaCheck;

/// α checked against `InitNode` for each node id and over every value of each type with at most
/// 2^16 values this crate can build, with the types it does not enumerate and why.
pub(crate) fn alpha_check(oracle: &Oracle) -> AlphaCheck {
    let mut alpha = AlphaCheck::default();
    alpha.init_nodes(oracle, 0..3, init_node);
    alpha.values(oracle, ("bool", None), 2, &[false, true]);
    alpha.values(oracle, ("Int", None), 3, &(0..=2).collect::<Vec<Int>>());
    alpha.values(oracle, ("Set", None), 8, &subsets(0..=2));
    node::check(&mut alpha, oracle);
    local_event::check(&mut alpha, oracle);
    message::check(&mut alpha, oracle);
    event::check(&mut alpha, oracle);
    message_seq2::check(&mut alpha, oracle);
    server_term_read_set::check(&mut alpha, oracle);
    skipped(&mut alpha);
    alpha
}

/// The types not enumerated, each with the reason.
fn skipped(alpha: &mut AlphaCheck) {
    alpha.skip("NodeOut", "more than 2^16 values");
    alpha.skip("MessageSet", "more than 2^16 values");
    alpha.skip("ServerTermReadServerSet", "more than 2^16 values");
    alpha.skip("RaftReadsCluster", "more than 2^16 values");
    alpha.skip("[Node; 3]", "more than 2^16 values");
}
