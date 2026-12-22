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
// Content:    sha256 fea9bf66c68538c3119a3b293a8cdd083b303d412b2abb824f3c9f7f9eaab057

//! The arm of `step` for the event `AppendEntriesResponse`.

use crate::{advance_commit, at_mut, lead, narrow, quiet, update_term, Int, Node, NodeOut, Role};

/// From the arm `e.tag = "AppendEntriesResponse"` of `Step` (RaftServer.tla:210).
pub(crate) fn step_append_entries_response(
    s: Node,
    e_from: Int,
    e_term: Int,
    e_success: bool,
    e_match_index: Int,
) -> NodeOut {
    let u = update_term(s, i32::from(e_term));
    if (u.state == Role::Leader) && (e_term == u.current_term) {
        if e_success {
            lead(advance_commit({
                let mut r = u;
                if let Some(slot) = at_mut(&mut r.next_index, i32::from(e_from)) {
                    *slot = narrow(i32::from(e_match_index) + 1);
                }
                if let Some(slot) = at_mut(&mut r.match_index, i32::from(e_from)) {
                    let old = i32::from(*slot);
                    *slot = narrow(if i32::from(e_match_index) > old {
                        i32::from(e_match_index)
                    } else {
                        old
                    });
                }
                r
            }))
        } else {
            lead({
                let mut r = u;
                if let Some(slot) = at_mut(&mut r.next_index, i32::from(e_from)) {
                    let old = i32::from(*slot);
                    *slot = narrow(if old > 1 { old - 1 } else { 1 });
                }
                r
            })
        }
    } else {
        quiet(u)
    }
}
