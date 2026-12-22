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
// Content:    sha256 2a6f3ada45e468f5c859a78bbf546b7f1d317cbe28b554994104714b6f291201

//! The arm of `step` for the event `Timeout`.

use crate::{
    bit, narrow, other, promote, quiet, request_vote, MessageSeq2, Node, NodeOut, Role, MAX_TERM, N,
};

/// From the arm `e.tag = "Timeout"` of `Step` (RaftServer.tla:166).
pub(crate) fn step_timeout(s: Node) -> NodeOut {
    if (s.state != Role::Leader) && (i32::from(s.current_term) < MAX_TERM) {
        let c = promote({
            let mut r = s;
            let old = i32::from(r.current_term);
            r.current_term = narrow(old + 1);
            r.state = Role::Candidate;
            r.voted_for = s.me;
            r.votes_granted = bit(i32::from(s.me));
            r
        });
        NodeOut {
            node: c,
            out: MessageSeq2::from_fn(N - 1, |i| request_vote(c, other(i32::from(s.me), i))),
        }
    } else {
        quiet(s)
    }
}
