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
// Content:    sha256 a6ac07db6214a8812b79fe7337ef6031cd0a0b8b998fb9c5593e754845ede9c4

//! Every value of `Node` (ElectionNode.tla:24), and α checked over them.

use election::Node;
use ultrastate_tla::Oracle;

use super::combine::subsets;
use crate::AlphaCheck;

/// Checks α over every value of `Node`, whose TLA+ set has 192 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Node", Some("Node")), 192, &values());
}

/// Every value of `Node`: those `try_new` accepts among the combinations of candidate field values,
/// each field's values with every integer of the model and one beyond either end for an integer and
/// both Booleans for a Boolean.
pub(super) fn values() -> Vec<Node> {
    let mut all = Vec::new();
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in subsets(0..=2) {
                for x3 in [false, true] {
                    all.extend(Node::try_new(x0, x1, x2, x3));
                }
            }
        }
    }
    all
}
