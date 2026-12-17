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
// Content:    sha256 169e2b00be59f407cd2c180a53ca2ee70bf7cdffa242e9d0b48e5c6ce955ec76

//! Every value of `NodeOut` (ElectionNode.tla:39), and α checked over them.

use election::NodeOut;
use ultrastate_tla::Oracle;

use super::combine::options;
use crate::AlphaCheck;

/// Checks α over every value of `NodeOut`, whose type has 3648 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("NodeOut", None), 3648, &values());
}

/// Every value of `NodeOut`: those `try_new` accepts among the combinations of candidate field
/// values, each field's values with every integer of the model and one beyond either end for an
/// integer and both Booleans for a Boolean.
pub(super) fn values() -> Vec<NodeOut> {
    let mut all = Vec::new();
    for x0 in super::node::values() {
        for x1 in options(super::message::values()) {
            all.extend(NodeOut::try_new(x0, x1));
        }
    }
    all
}
