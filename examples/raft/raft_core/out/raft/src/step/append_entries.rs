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
// Content:    sha256 b358483d040d4bad7c7669770a56b50e1b948bced2240a75b78fb516fc475d64

//! The arm of `step` for the event `AppendEntries`.

use crate::{
    append_entries_response, follow, matches, merge, narrow, quiet, send, update_term, EntrySeq1,
    Int, Node, NodeOut, Role,
};

/// From the arm `e.tag = "AppendEntries"` of `Step` (RaftServer.tla:196).
pub(crate) fn step_append_entries(
    s: Node,
    e_term: Int,
    e_leader_id: Int,
    e_prev_log_index: Int,
    e_prev_log_term: Int,
    e_entries: EntrySeq1,
    e_leader_commit: Int,
) -> NodeOut {
    let u = update_term(s, i32::from(e_term));
    let last = i32::from(e_prev_log_index) + e_entries.len();
    if e_term < u.current_term {
        send(
            u,
            append_entries_response(u, i32::from(e_leader_id), false, 0),
        )
    } else {
        if u.state == Role::Leader {
            quiet(u)
        } else {
            let f = follow(u);
            if !matches(
                f.log,
                i32::from(e_prev_log_index),
                i32::from(e_prev_log_term),
                e_entries,
            ) {
                send(
                    f,
                    append_entries_response(f, i32::from(e_leader_id), false, 0),
                )
            } else {
                let g = {
                    let mut r = f;
                    r.log = merge(f.log, i32::from(e_prev_log_index), e_entries);
                    let old = i32::from(r.commit_index);
                    r.commit_index = narrow(if i32::from(e_leader_commit) < last {
                        if i32::from(e_leader_commit) > old {
                            i32::from(e_leader_commit)
                        } else {
                            old
                        }
                    } else {
                        if last > old {
                            last
                        } else {
                            old
                        }
                    });
                    r
                };
                send(
                    g,
                    append_entries_response(g, i32::from(e_leader_id), true, last),
                )
            }
        }
    }
}
