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
// Content:    sha256 76cf4a849b7d7cb11266742972087cf03ed6657890f1dfcf23cf25eed04f05dc

//! Every value of `NodeOut` (RaftSessions.tla:53), and α checked over them.

use raft_sessions::NodeOut;
use ultrastate_tla::Oracle;

use super::combine::options;
use crate::AlphaCheck;

/// Checks α over every value of `NodeOut`, whose type has 1200 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("NodeOut", None), 1200, &values());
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
