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
// Content:    sha256 bae6f3c2b29b46c7ed76a150d1c80754b2de284339d124a11952420345f24c67

//! The arm of `step` for the event `RequestVoteResponse`.

use crate::{bit, lead, promote, quiet, update_term, Int, Node, NodeOut, Role};

/// From the arm `e.tag = "RequestVoteResponse"` of `Step` (RaftServer.tla:186).
pub(crate) fn step_request_vote_response(
    s: Node,
    e_from: Int,
    e_term: Int,
    e_vote_granted: bool,
) -> NodeOut {
    let u = update_term(s, i32::from(e_term));
    if (u.state == Role::Candidate) && (e_term == u.current_term) && e_vote_granted {
        lead(promote({
            let mut r = u;
            let old = r.votes_granted;
            r.votes_granted = old | bit(i32::from(e_from));
            r
        }))
    } else {
        quiet(u)
    }
}
