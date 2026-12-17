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
// Content:    sha256 4db5e9ea58eb5acd7ae90013ace2ae8cbcc5b9c1aedf1c8d3b5ab61da59f3d91

//! The arm of `step` for the event `Snapshot`.

use crate::{quiet, Int, Node, NodeOut};

/// From the arm `e.tag = "Snapshot"` of `Step` (RaftSessions.tla:64).
pub(crate) fn step_snapshot(s: Node, e_at: Int, e_last: [Int; 2]) -> NodeOut {
    if e_at > s.at {
        quiet({
            let mut r = s;
            r.at = e_at;
            r.last = e_last;
            r.run = false;
            r
        })
    } else {
        quiet(s)
    }
}
