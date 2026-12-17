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
// Content:    sha256 545a9c5054b5e95c0b561efd63882b5bf5288ba5c64b4cab57d15509e5fa9bf5

//! Every value of `Node` (RaftReads.tla:35), and α checked over them.

use raft_reads::Node;
use ultrastate_tla::Oracle;

use super::combine::subsets;
use crate::AlphaCheck;

/// Checks α over every value of `Node`, whose TLA+ set has 768 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Node", Some("Node")), 768, &values());
}

/// Every value of `Node`: those `try_new` accepts among the combinations of candidate field values,
/// each field's values with every integer of the model and one beyond either end for an integer and
/// both Booleans for a Boolean.
pub(super) fn values() -> Vec<Node> {
    let mut all = Vec::new();
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            for x2 in -1..=3 {
                for x3 in -1..=3 {
                    for x4 in -1..=3 {
                        for x5 in -1..=3 {
                            for x6 in subsets(0..=2) {
                                all.extend(Node::try_new(x0, x1, x2, x3, x4, x5, x6));
                            }
                        }
                    }
                }
            }
        }
    }
    all
}
