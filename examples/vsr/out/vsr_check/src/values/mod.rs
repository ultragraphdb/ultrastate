// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 fe0757bc535bdb6c78f1e7e76ebbd13be422c07b460e7eb61c58be337eb82dcc

//! Every value of each type of `vsr` with at most 2^16 values that this crate can build, and α
//! checked over them and against `InitNode`.

mod combine;
mod commitment;
mod commitment_seq1;
mod event;
mod int_seq1;
mod local_event;
mod message;
mod status;

use ultrastate_tla::Oracle;
use vsr::{init_node, Int};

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
    int_seq1::check(&mut alpha, oracle);
    local_event::check(&mut alpha, oracle);
    message::check(&mut alpha, oracle);
    event::check(&mut alpha, oracle);
    commitment::check(&mut alpha, oracle);
    commitment_seq1::check(&mut alpha, oracle);
    alpha.values(oracle, ("[Int; 3]", None), 8, &arrays::<_, 3>(0..=1));
    skipped(&mut alpha);
    alpha
}

/// The types not enumerated, each with the reason.
fn skipped(alpha: &mut AlphaCheck) {
    alpha.skip("Node", "more than 2^16 values");
    alpha.skip("MessageSeq2", "more than 2^16 values");
    alpha.skip("NodeOut", "more than 2^16 values");
    alpha.skip("MessageSet", "more than 2^16 values");
    alpha.skip("VsrCluster", "more than 2^16 values");
    alpha.skip("[Node; 3]", "more than 2^16 values");
}
