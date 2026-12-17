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
// Content:    sha256 439a53b0e9eac0cd69fce42e75415b20699ce5ffd5cd35cfbc123c855112cefb

//! Every value of `Command` (RaftSessionsCluster.tla:27), and α checked over them.

use raft_sessions::Command;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Command`, whose TLA+ set has 2 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Command", Some("Command")), 2, &values());
}

/// Every value of `Command`: those `try_new` accepts among the combinations of candidate field
/// values, each field's values with every integer of the model and one beyond either end for an
/// integer and both Booleans for a Boolean.
pub(super) fn values() -> Vec<Command> {
    let mut all = Vec::new();
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            all.extend(Command::try_new(x0, x1));
        }
    }
    all
}
