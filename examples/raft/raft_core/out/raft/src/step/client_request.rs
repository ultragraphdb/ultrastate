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
// Content:    sha256 0ffefba4cd996c1a41d24a6e5d84212b7fc8dc4f229bc4876f7399c6e1b68077

//! The arm of `step` for the event `ClientRequest`.

use crate::{advance_commit, lead, quiet, Entry, Int, Node, NodeOut, Role, MAX_LOG};

/// From the arm `e.tag = "ClientRequest"` of `Step` (RaftServer.tla:191).
pub(crate) fn step_client_request(s: Node, e_v: Int) -> NodeOut {
    if (s.state == Role::Leader) && (s.log.len() < MAX_LOG) {
        lead(advance_commit({
            let mut r = s;
            let old = r.log;
            r.log = old.push(Entry {
                term: s.current_term,
                val: e_v,
            });
            r
        }))
    } else {
        quiet(s)
    }
}
