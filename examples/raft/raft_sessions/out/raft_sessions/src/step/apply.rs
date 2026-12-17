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
// Content:    sha256 83ebb4479cd9a9fe6b286597c89e90b9e3edfab5166ca24b41f4e1405d620d6c

//! The arm of `step` for the event `Apply`.

use crate::{at, at_mut, narrow, quiet, Int, Node, NodeOut, MAX_INDEX};

/// From the arm `e.tag = "Apply"` of `Step` (RaftSessions.tla:57).
pub(crate) fn step_apply(s: Node, e_client: Int, e_serial: Int) -> NodeOut {
    if i32::from(s.at) == MAX_INDEX {
        quiet(s)
    } else {
        if i32::from(e_serial) > i32::from(at(&s.last, i32::from(e_client))) {
            quiet({
                let mut r = s;
                let old = i32::from(r.at);
                r.at = narrow(old + 1);
                if let Some(slot) = at_mut(&mut r.last, i32::from(e_client)) {
                    *slot = e_serial;
                }
                r.run = true;
                r
            })
        } else {
            quiet({
                let mut r = s;
                let old = i32::from(r.at);
                r.at = narrow(old + 1);
                r.run = false;
                r
            })
        }
    }
}
