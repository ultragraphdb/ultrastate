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
// Content:    sha256 0169b78c13553c43a5acb1283b70cd42222288acbdc13e0e4199eeb67d8661f4

//! Every value of `Message` (RaftSessions.tla:43), and α checked over them.

use raft_sessions::Message;
use ultrastate_tla::Oracle;

use super::combine::arrays;
use crate::AlphaCheck;

/// Checks α over every value of `Message`, whose TLA+ set has 24 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Message", Some("Message")), 24, &values());
}

/// Every value of `Message`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Message> {
    let mut all = Vec::new();
    snapshot_values(&mut all);
    all
}

/// The values of `Message` tagged `Snapshot`.
fn snapshot_values(all: &mut Vec<Message>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            for x2 in arrays::<_, 2>(0..=1) {
                all.extend(Message::snapshot(x0, x1, x2));
            }
        }
    }
}
