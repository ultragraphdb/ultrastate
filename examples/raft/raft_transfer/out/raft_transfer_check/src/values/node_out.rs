// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 547db2b32acfbd4ef3562e45c21b2effeb5ce63a9c12b244f0fad96124375507

//! Every value of `NodeOut` (RaftTransfer.tla:52), and α checked over them.

use raft_transfer::NodeOut;
use ultrastate_tla::Oracle;

use super::combine::options;
use crate::AlphaCheck;

/// Checks α over every value of `NodeOut`, whose type has 504 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("NodeOut", None), 504, &values());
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
