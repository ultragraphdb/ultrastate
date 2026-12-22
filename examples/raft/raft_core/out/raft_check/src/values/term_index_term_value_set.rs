// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 8494bb6fad54ed3c01ec764e673d38baa718a05d36f886e71ac984e39e35e99e

//! Every value of `TermIndexTermValueSet` (RaftCluster.tla:66), and α checked over them.

use raft::TermIndexTermValueSet;
use ultrastate_tla::Oracle;

use super::combine::sets;
use crate::AlphaCheck;

/// Checks α over every value of `TermIndexTermValueSet`, whose type has 4096 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("TermIndexTermValueSet", None), 4096, &values());
}

/// Every value of `TermIndexTermValueSet`: each set `try_from_elements` builds of a subset of its
/// elements and of a tuple outside them.
pub(super) fn values() -> Vec<TermIndexTermValueSet> {
    let mut elements = Vec::new();
    for x0 in 0..=1 {
        for x1 in 0..=2 {
            for x2 in 0..=1 {
                for x3 in 0..=0 {
                    elements.push((x0, x1, x2, x3));
                }
            }
        }
    }
    elements.push((-1, 0, 0, 0));
    sets(&elements, TermIndexTermValueSet::try_from_elements)
}
