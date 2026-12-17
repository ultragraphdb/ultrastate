// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 40116b770fdc345ee1b3b90571a23e65b02da9fb2d580fdfa72e9eebe3d4c6a5

//! Every value of each type of `election` with at most 2^16 values that this crate can build, and
//! α checked over them and against `InitNode`.

mod combine;
mod event;
mod local_event;
mod message;
mod node;
mod node_out;

use election::{init_node, Int};
use ultrastate_tla::Oracle;

use self::combine::{options, subsets};
use crate::AlphaCheck;

/// α checked against `InitNode` for each node id and over every value of each type with at most
/// 2^16 values this crate can build, with the types it does not enumerate and why.
pub(crate) fn alpha_check(oracle: &Oracle) -> AlphaCheck {
    let mut alpha = AlphaCheck::default();
    alpha.init_nodes(oracle, 0..3, init_node);
    alpha.values(oracle, ("bool", None), 2, &[false, true]);
    alpha.values(oracle, ("Int", None), 4, &(-1..=2).collect::<Vec<Int>>());
    alpha.values(oracle, ("Set", None), 8, &subsets(0..=2));
    node::check(&mut alpha, oracle);
    local_event::check(&mut alpha, oracle);
    message::check(&mut alpha, oracle);
    event::check(&mut alpha, oracle);
    node_out::check(&mut alpha, oracle);
    alpha.values(
        oracle,
        ("Option<Message>", None),
        19,
        &options(message::values()),
    );
    skipped(&mut alpha);
    alpha
}

/// The types not enumerated, each with the reason.
fn skipped(alpha: &mut AlphaCheck) {
    alpha.skip("MessageSet", "more than 2^16 values");
    alpha.skip("ElectionCluster", "more than 2^16 values");
    alpha.skip("[Node; 3]", "more than 2^16 values");
}
