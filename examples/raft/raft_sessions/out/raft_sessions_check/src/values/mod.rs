// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 8c52a3e7c6d151bfbaec73613edbd244533d8f7d8a28391720f166d68d460697

//! Every value of each type of `raft_sessions` with at most 2^16 values that this crate can build,
//! and α checked over them and against `InitNode`.

mod combine;
mod command;
mod command_seq2;
mod event;
mod local_event;
mod message;
mod node;
mod node_out;

use raft_sessions::{init_node, Int};
use ultrastate_tla::Oracle;

use self::combine::{arrays, options, subsets};
use crate::AlphaCheck;

/// α checked against `InitNode` for each node id and over every value of each type with at most
/// 2^16 values this crate can build, with the types it does not enumerate and why.
pub(crate) fn alpha_check(oracle: &Oracle) -> AlphaCheck {
    let mut alpha = AlphaCheck::default();
    alpha.init_nodes(oracle, 0..2, init_node);
    alpha.values(oracle, ("bool", None), 2, &[false, true]);
    alpha.values(oracle, ("Int", None), 3, &(0..=2).collect::<Vec<Int>>());
    alpha.values(oracle, ("Set", None), 8, &subsets(0..=2));
    node::check(&mut alpha, oracle);
    local_event::check(&mut alpha, oracle);
    message::check(&mut alpha, oracle);
    event::check(&mut alpha, oracle);
    node_out::check(&mut alpha, oracle);
    command::check(&mut alpha, oracle);
    command_seq2::check(&mut alpha, oracle);
    alpha.values(oracle, ("[Int; 2]", None), 4, &arrays::<_, 2>(0..=1));
    alpha.values(
        oracle,
        ("Option<Message>", None),
        25,
        &options(message::values()),
    );
    alpha.values(
        oracle,
        ("[Node; 2]", None),
        2304,
        &arrays::<_, 2>(node::values()),
    );
    skipped(&mut alpha);
    alpha
}

/// The types not enumerated, each with the reason.
fn skipped(alpha: &mut AlphaCheck) {
    alpha.skip("MessageSet", "more than 2^16 values");
    alpha.skip("RaftSessionsCluster", "more than 2^16 values");
}
